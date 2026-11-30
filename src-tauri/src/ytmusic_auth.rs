//! YouTube Music authentication via embedded WebView
//!
//! Based on Revera's approach: open Google sign-in in WebView,
//! wait for redirect to music.youtube.com, then extract cookies.

use std::sync::Arc;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WebviewWindow};
use parking_lot::Mutex;
use tokio::sync::oneshot;
use serde::{Deserialize, Serialize};
use crate::Result;
use crate::database::Database;
use url::Url;

/// YTMusic authentication state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YTMusicAuthState {
    pub authenticated: bool,
    pub cookies: Option<String>, // Stored encrypted
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl Default for YTMusicAuthState {
    fn default() -> Self {
        Self {
            authenticated: false,
            cookies: None,
            expires_at: None,
        }
    }
}

/// Cookie jar for YouTube Music
#[derive(Debug, Clone, Serialize, Deserialize)]
struct YTMusicCookies {
    sapisid: Option<String>,
    secure_3papisid: Option<String>,
    other: std::collections::HashMap<String, String>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

impl YTMusicCookies {
    fn to_cookie_header(&self) -> String {
        let mut parts = Vec::new();
        if let Some(s) = &self.sapisid {
            parts.push(format!("SAPISID={}", s));
        }
        if let Some(s) = &self.secure_3papisid {
            parts.push(format!("__Secure-3PAPISID={}", s));
        }
        for (k, v) in &self.other {
            parts.push(format!("{}={}", k, v));
        }
        parts.join("; ")
    }

    fn is_valid(&self) -> bool {
        self.sapisid.is_some() || self.secure_3papisid.is_some()
    }
}

/// YouTube Music authentication manager
pub struct YTMusicAuth {
    app_handle: AppHandle,
    db: Arc<Database>,
    shared_cookies: Arc<Mutex<Option<String>>>,
    state: Arc<Mutex<YTMusicAuthState>>,
    auth_window: Arc<Mutex<Option<WebviewWindow>>>,
    pending_auth: Arc<Mutex<Option<oneshot::Sender<Result<String>>>>>,
}

impl YTMusicAuth {
    // YouTube Music sign-in URL (same as Revera/InnerTune)
    const SIGN_IN_URL: &'static str = "https://accounts.google.com/ServiceLogin?ltmpl=music&service=youtube&passive=true&continue=https%3A%2F%2Fwww.youtube.com%2Fsignin%3Faction_handle_signin%3Dtrue%26next%3Dhttps%253A%252F%252Fmusic.youtube.com%252F";
    const MUSIC_URL: &'static str = "https://music.youtube.com/";
    const YOUTUBE_URL: &'static str = "https://www.youtube.com/";
    
    pub fn new(app_handle: AppHandle, db: Arc<Database>, shared_cookies: Arc<Mutex<Option<String>>>) -> Self {
        Self {
            app_handle: app_handle.clone(),
            db,
            shared_cookies,
            state: Arc::new(Mutex::new(YTMusicAuthState::default())),
            auth_window: Arc::new(Mutex::new(None)),
            pending_auth: Arc::new(Mutex::new(None)),
        }
    }

    /// Start the OAuth flow - opens WebView for Google sign-in
    pub async fn start_auth_flow(&self) -> Result<()> {
        let (tx, rx) = oneshot::channel();
        *self.pending_auth.lock() = Some(tx);

        // Clone for the navigation callback, which gets moved into the builder
        let auth_clone = self.clone_for_callback();

        // Create auth window. In Tauri 2 `on_navigation` only exists on
        // `WebviewWindowBuilder`, so the listener has to be chained before
        // `.build()`. Returning `true` lets the navigation proceed.
        let window = WebviewWindowBuilder::new(
            &self.app_handle,
            "ytmusic-auth",
            WebviewUrl::External(Url::parse(Self::SIGN_IN_URL)?),
        )
        .title("Iniciar sesión en YouTube Music")
        .inner_size(500.0, 700.0)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(true)
        .always_on_top(true)
        .on_navigation(move |url| {
            let url_str = url.to_string();
            tracing::debug!("YTMusic auth navigation: {}", url_str);

            // Check if we've reached YouTube Music (sign-in complete)
            if Self::is_sign_in_done(&url_str) {
                tracing::info!("YouTube Music sign-in detected: {}", url_str);
                // Give a moment for cookies to be set
                std::thread::sleep(std::time::Duration::from_millis(500));
                auth_clone.extract_cookies_and_complete();
            }
            true
        })
        .build()?;

        *self.auth_window.lock() = Some(window);

        // Wait for completion with timeout. The channel payload is itself a
        // `Result<String, crate::Error>` (the cookie header, or why extracting
        // it failed), so a successful receive adds one `Result` layer on top of
        // the timeout's own: Ok(Ok(Ok(cookies))) / Ok(Ok(Err(e))) / Ok(Err(_)).
        match tokio::time::timeout(std::time::Duration::from_secs(180), rx).await {
            Ok(Ok(Ok(cookies))) => {
                self.save_cookies(&cookies).await?;
                Ok(())
            }
            Ok(Ok(Err(e))) => Err(e),
            Ok(Err(e)) => Err(crate::Error::Recv(e)),
            Err(_) => {
                self.close_auth_window().await;
                Err(crate::Error::Timeout("YouTube Music sign-in timed out".to_string()))
            }
        }
    }

    /// Check if sign-in is complete (reached music.youtube.com).
    /// Accepts the bare origin as well as any path under it, matching how the
    /// web app itself detects it (Revera's `signInDone`).
    fn is_sign_in_done(url: &str) -> bool {
        let origin = Self::MUSIC_URL.trim_end_matches('/');
        url == origin || url.starts_with(&format!("{}/", origin))
    }

    /// Extract cookies from the WebView
    fn extract_cookies_and_complete(&self) {
        let app_handle = self.app_handle.clone();
        let pending = self.pending_auth.clone();
        
        tauri::async_runtime::spawn(async move {
            // Get cookies from WebView
            let cookies = Self::get_webview_cookies(&app_handle).await;
            
            if let Some(tx) = pending.lock().take() {
                let _ = tx.send(cookies);
            }
            
            // Close window after a short delay
            tokio::time::sleep(std::time::Duration::from_millis(1000)).await;
            if let Some(window) = app_handle.get_webview_window("ytmusic-auth") {
                let _ = window.close();
            }
        });
    }

    /// Get cookies from the WebView.
    ///
    /// Tauri 2 exposes cookies on the webview window itself (`WebviewWindow::cookies`),
    /// returning every cookie in the runtime's store including HTTP-only and secure
    /// ones. Note the documented caveat: on Windows this deadlocks inside a
    /// synchronous command or event handler, which is why the caller runs it from a
    /// spawned task rather than inline.
    async fn get_webview_cookies(app_handle: &AppHandle) -> Result<String> {
        let window = app_handle
            .get_webview_window("ytmusic-auth")
            .ok_or_else(|| crate::Error::AuthFailed("Sign-in window is gone".to_string()))?;

        let cookies = window.cookies()?;

        // Keep the cookies the InnerTube session needs. Everything lives under
        // Google's domains, so an allow-list by name is enough.
        let mut all_cookies: Vec<String> = Vec::new();
        for cookie in cookies {
            let name = cookie.name().to_lowercase();
            let keep = name.contains("sapisid")
                || name == "sid"
                || name == "hsid"
                || name == "ssid"
                || name == "apisid"
                || name == "login_info"
                || name == "pref"
                || name == "__secure-1psid"
                || name == "__secure-3psid";
            if keep {
                all_cookies.push(format!("{}={}", cookie.name(), cookie.value()));
            }
        }

        if all_cookies.is_empty() {
            return Err(crate::Error::AuthFailed(
                "No YouTube Music cookies found after sign-in".to_string(),
            ));
        }

        Ok(all_cookies.join("; "))
    }

    /// Save cookies to database (encrypted) and shared storage
    async fn save_cookies(&self, cookie_header: &str) -> Result<()> {
        if cookie_header.trim().is_empty() {
            return Err(crate::Error::AuthFailed("No cookies received from YouTube Music".to_string()));
        }

        let cookies = Self::parse_cookies(cookie_header);
        if !cookies.is_valid() {
            return Err(crate::Error::AuthFailed("Invalid YouTube Music cookies (missing SAPISID)".to_string()));
        }

        let encrypted = self.encrypt_cookies(&cookies)?;
        self.db.set_setting("ytmusic_cookies", &encrypted).await?;

        // Update shared cookie storage for YTMusicClient
        *self.shared_cookies.lock() = Some(cookie_header.to_string());

        let mut state = self.state.lock();
        state.authenticated = true;
        state.cookies = Some(encrypted);
        state.expires_at = Some(chrono::Utc::now() + chrono::Duration::days(30)); // Cookies typically last long

        Ok(())
    }

    /// Parse cookie header into structured format
    fn parse_cookies(header: &str) -> YTMusicCookies {
        let mut cookies = YTMusicCookies {
            sapisid: None,
            secure_3papisid: None,
            other: std::collections::HashMap::new(),
            updated_at: chrono::Utc::now(),
        };

        for part in header.split(';') {
            let part = part.trim();
            if let Some(eq_pos) = part.find('=') {
                let name = part[..eq_pos].trim().to_lowercase();
                let value = part[eq_pos + 1..].trim().to_string();
                
                match name.as_str() {
                    "sapisid" => cookies.sapisid = Some(value),
                    "__secure-3papisid" => cookies.secure_3papisid = Some(value),
                    _ => { cookies.other.insert(name, value); }
                }
            }
        }
        cookies
    }

    /// Load cookies from database on startup
    pub async fn load_saved_cookies(&self) -> Result<()> {
        if let Some(encrypted) = self.db.get_setting("ytmusic_cookies").await? {
            let cookies = self.decrypt_cookies(&encrypted)?;
            if cookies.is_valid() && cookies.updated_at > chrono::Utc::now() - chrono::Duration::days(60) {
                let mut state = self.state.lock();
                state.authenticated = true;
                state.cookies = Some(encrypted);
                state.expires_at = Some(cookies.updated_at + chrono::Duration::days(30));
                
                // Also populate shared cookies
                *self.shared_cookies.lock() = Some(cookies.to_cookie_header());
            }
        }
        Ok(())
    }

    /// Get valid cookie header for API requests
    pub async fn get_cookie_header(&self) -> Result<Option<String>> {
        // First check shared cookies (most up-to-date)
        if let Some(cookies) = self.shared_cookies.lock().as_ref() {
            let parsed = Self::parse_cookies(cookies);
            if parsed.is_valid() {
                return Ok(Some(parsed.to_cookie_header()));
            }
        }
        
        // Fallback to encrypted storage
        let state = self.state.lock();
        if let Some(encrypted) = &state.cookies {
            let cookies = self.decrypt_cookies(encrypted)?;
            if cookies.is_valid() {
                return Ok(Some(cookies.to_cookie_header()));
            }
        }
        Ok(None)
    }

    /// Check authentication status
    pub async fn get_status(&self) -> YTMusicAuthState {
        self.state.lock().clone()
    }

    /// Logout and clear cookies
    pub async fn logout(&self) -> Result<()> {
        self.db.set_setting("ytmusic_cookies", "").await?;
        
        // Clear shared cookies
        *self.shared_cookies.lock() = None;
        
        // Also clear from WebView
        if let Some(window) = self.app_handle.get_webview_window("ytmusic-auth") {
            let _ = window.eval("document.cookie.split(';').forEach(c => document.cookie = c.replace(/^ +/, '').replace(/=.*/, '=;expires=Thu, 01 Jan 1970 00:00:00 UTC;path=/'));");
        }

        let mut state = self.state.lock();
        *state = YTMusicAuthState::default();
        Ok(())
    }

    /// Close auth window if open
    async fn close_auth_window(&self) {
        if let Some(window) = self.auth_window.lock().take() {
            let _ = window.close();
        }
    }

    // Encryption helpers (simplified - use proper encryption in production)
    fn encrypt_cookies(&self, cookies: &YTMusicCookies) -> Result<String> {
        // In production, use proper encryption with a key derived from system credentials
        // For now, just serialize with a simple obfuscation
        let json = serde_json::to_string(cookies)?;
        Ok(base64::encode(json))
    }

    fn decrypt_cookies(&self, encrypted: &str) -> Result<YTMusicCookies> {
        let json = String::from_utf8(base64::decode(encrypted)?)
            .map_err(|e| crate::Error::DecryptionError(e.to_string()))?;
        Ok(serde_json::from_str(&json)?)
    }

    fn clone_for_callback(&self) -> Self {
        Self {
            app_handle: self.app_handle.clone(),
            db: self.db.clone(),
            shared_cookies: self.shared_cookies.clone(),
            state: self.state.clone(),
            auth_window: self.auth_window.clone(),
            pending_auth: self.pending_auth.clone(),
        }
    }
}

// Helper trait for cloning Arc<Mutex<...>> in callbacks
impl Clone for YTMusicAuth {
    fn clone(&self) -> Self {
        Self {
            app_handle: self.app_handle.clone(),
            db: self.db.clone(),
            shared_cookies: self.shared_cookies.clone(),
            state: self.state.clone(),
            auth_window: self.auth_window.clone(),
            pending_auth: self.pending_auth.clone(),
        }
    }
}