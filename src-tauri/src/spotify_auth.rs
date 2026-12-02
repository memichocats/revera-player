//! Spotify OAuth2 PKCE authentication

use std::sync::Arc;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use oauth2::{
    basic::BasicClient, AuthUrl, TokenUrl, RedirectUrl, ClientId, ClientSecret,
    PkceCodeChallenge, PkceCodeVerifier, AuthorizationCode, Scope,
    AccessToken, RefreshToken, TokenResponse, EndpointSet, EndpointNotSet,
};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use tokio::sync::Mutex;
use crate::Result;
use crate::database::Database;

/// Spotify authentication state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpotifyAuthState {
    pub authenticated: bool,
    pub user_id: Option<String>,
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub product: Option<String>, // "premium", "free"
    pub expires_at: Option<DateTime<Utc>>,
    pub scopes: Vec<String>,
}

impl Default for SpotifyAuthState {
    fn default() -> Self {
        Self {
            authenticated: false,
            user_id: None,
            display_name: None,
            email: None,
            product: None,
            expires_at: None,
            scopes: vec![],
        }
    }
}

/// Spotify user profile
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpotifyUser {
    pub id: String,
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub product: Option<String>,
    pub images: Vec<SpotifyImage>,
    pub country: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpotifyImage {
    pub url: String,
    pub height: Option<u32>,
    pub width: Option<u32>,
}

/// Token storage
#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredTokens {
    access_token: String,
    refresh_token: String,
    expires_at: DateTime<Utc>,
    scopes: Vec<String>,
}

/// Spotify authentication manager
#[derive(Clone)]
pub struct SpotifyAuth {
    client: BasicClient<EndpointSet, EndpointNotSet, EndpointNotSet, EndpointNotSet, EndpointSet>,
    http_client: reqwest::Client,
    app_handle: AppHandle,
    db: Arc<Database>,
    state: Arc<Mutex<SpotifyAuthState>>,
    pkce_verifier: Arc<Mutex<Option<PkceCodeVerifier>>>,
    auth_window: Arc<Mutex<Option<tauri::WebviewWindow>>>,
}

impl SpotifyAuth {
    pub fn new(
        app_handle: AppHandle,
        db: Arc<Database>,
        client_id: String,
        client_secret: String,
    ) -> Result<Self> {
        let auth_url = AuthUrl::new("https://accounts.spotify.com/authorize".to_string())?;
        let token_url = TokenUrl::new("https://accounts.spotify.com/api/token".to_string())?;
        let redirect_url = RedirectUrl::new("http://127.0.0.1:8888/callback".to_string())?;

        // oauth2 5.x uses a typestate builder: endpoints must be set via setters.
        let client = BasicClient::new(ClientId::new(client_id))
            .set_client_secret(ClientSecret::new(client_secret))
            .set_auth_uri(auth_url)
            .set_token_uri(token_url)
            .set_redirect_uri(redirect_url);

        Ok(Self {
            client,
            http_client: reqwest::Client::new(),
            app_handle,
            db,
            state: Arc::new(Mutex::new(SpotifyAuthState::default())),
            pkce_verifier: Arc::new(Mutex::new(None)),
            auth_window: Arc::new(Mutex::new(None)),
        })
    }

    /// Clone for use inside the auth window's navigation callback.
    fn clone_for_callback(&self) -> Self {
        Self {
            client: self.client.clone(),
            http_client: self.http_client.clone(),
            app_handle: self.app_handle.clone(),
            db: self.db.clone(),
            state: self.state.clone(),
            pkce_verifier: self.pkce_verifier.clone(),
            auth_window: self.auth_window.clone(),
        }
    }

    /// Start the OAuth2 PKCE flow
    pub async fn start_auth_flow(&self) -> Result<String> {
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        *self.pkce_verifier.lock().await = Some(verifier);

        let (auth_url, _csrf_token) = self.client
            .authorize_url(|| oauth2::CsrfToken::new_random())
            .add_scope(Scope::new("user-read-private".to_string()))
            .add_scope(Scope::new("user-read-email".to_string()))
            .add_scope(Scope::new("playlist-read-private".to_string()))
            .add_scope(Scope::new("playlist-read-collaborative".to_string()))
            .add_scope(Scope::new("user-library-read".to_string()))
            .add_scope(Scope::new("user-top-read".to_string()))
            .add_scope(Scope::new("user-read-recently-played".to_string()))
            .add_scope(Scope::new("user-read-playback-state".to_string()))
            .add_scope(Scope::new("user-modify-playback-state".to_string()))
            .add_scope(Scope::new("streaming".to_string()))
            .set_pkce_challenge(challenge)
            .url();

        // Intercept the OAuth redirect. Nothing listens on 127.0.0.1:8888, so
        // without this the WebView would just fail to load the callback and the
        // flow would stall with no code ever exchanged.
        let redirect_clone = self.clone_for_callback();

        // Open auth window. In Tauri 2, `on_navigation` only exists on
        // `WebviewWindowBuilder` (it consumes and returns the builder and
        // returning `false` cancels the navigation), so the closure must be
        // part of the builder chain before `.build()`.
        let window = WebviewWindowBuilder::new(
            &self.app_handle,
            "spotify-auth",
            WebviewUrl::External(auth_url.clone()),
        )
        .title("Iniciar sesión en Spotify")
        .inner_size(500.0, 700.0)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(true)
        .on_navigation(move |url| {
            let is_callback = url.host_str() == Some("127.0.0.1")
                && url.port_or_known_default() == Some(8888)
                && url.path() == "/callback";
            if !is_callback {
                return true;
            }

            let code = url
                .query_pairs()
                .find(|(k, _)| k == "code")
                .map(|(_, v)| v.into_owned());
            let error = url
                .query_pairs()
                .find(|(k, _)| k == "error")
                .map(|(_, v)| v.into_owned());

            if let Some(code) = code {
                // `on_navigation` is an `Fn` closure, so it may run more than once:
                // clone the auth state instead of moving the captured value.
                let redirect = redirect_clone.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(e) = redirect.handle_callback(code).await {
                        tracing::error!("Spotify token exchange failed: {}", e);
                    }
                });
            } else {
                tracing::warn!("Spotify auth denied or failed: {:?}", error);
            }

            // Never let the WebView actually load the callback URL.
            false
        })
        .build()?;

        *self.auth_window.lock().await = Some(window);

        Ok(auth_url.to_string())
    }

    /// Handle the OAuth callback
    pub async fn handle_callback(&self, code: String) -> Result<()> {
        let verifier = self.pkce_verifier.lock().await.take()
            .ok_or_else(|| crate::Error::AuthFailed("PKCE verifier not found".to_string()))?;

        let token_result = self.client
            .exchange_code(AuthorizationCode::new(code))
            .set_pkce_verifier(verifier)
            .request_async(&self.http_client)
            .await
            .map_err(|e| crate::Error::AuthFailed(e.to_string()))?;

        let access_token = token_result.access_token().secret().to_string();
        let refresh_token = token_result.refresh_token()
            .ok_or_else(|| crate::Error::AuthFailed("No refresh token received".to_string()))?
            .secret()
            .to_string();
        let expires_in = token_result.expires_in()
            .unwrap_or(std::time::Duration::from_secs(3600));
        let expires_at = Utc::now() + chrono::Duration::from_std(expires_in).unwrap();
        let scopes: Vec<String> = token_result.scopes()
            .map(|s| s.iter().map(|scope| scope.to_string()).collect())
            .unwrap_or_default();

        // Store tokens
        let stored = StoredTokens {
            access_token: access_token.clone(),
            refresh_token: refresh_token.clone(),
            expires_at,
            scopes: scopes.clone(),
        };
        self.db.set_setting("spotify_tokens", &serde_json::to_string(&stored)?).await?;

        // Fetch user profile
        let user = self.fetch_user_profile(&access_token).await?;

        // Update state
        let mut state = self.state.lock().await;
        state.authenticated = true;
        state.user_id = Some(user.id);
        state.display_name = user.display_name;
        state.email = user.email;
        state.product = user.product;
        state.expires_at = Some(expires_at);
        state.scopes = scopes;

        // Close auth window
        if let Some(window) = self.auth_window.lock().await.take() {
            let _ = window.close();
        }

        Ok(())
    }

    /// Fetch user profile from Spotify
    async fn fetch_user_profile(&self, access_token: &str) -> Result<SpotifyUser> {
        let client = reqwest::Client::new();
        let response = client
            .get("https://api.spotify.com/v1/me")
            .bearer_auth(access_token)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(crate::Error::AuthFailed("Failed to fetch user profile".to_string()));
        }

        let user = response.json::<SpotifyUser>().await?;
        Ok(user)
    }

    /// Get current authentication state
    pub async fn get_status(&self) -> SpotifyAuthState {
        self.state.lock().await.clone()
    }

    /// Get valid access token (refresh if needed)
    pub async fn get_access_token(&self) -> Result<String> {
        let mut state = self.state.lock().await;
        
        if !state.authenticated {
            // Try to load from storage
            self.load_tokens().await?;
            state = self.state.lock().await;
        }

        if let Some(expires_at) = state.expires_at {
            if Utc::now() >= expires_at - chrono::Duration::minutes(5) {
                // Token expired or about to expire, refresh
                drop(state);
                self.refresh_access_token().await?;
                state = self.state.lock().await;
            }
        }

        let tokens_str = self.db.get_setting("spotify_tokens").await?;
        if let Some(tokens_str) = tokens_str {
            let tokens: StoredTokens = serde_json::from_str(&tokens_str)?;
            return Ok(tokens.access_token);
        }

        Err(crate::Error::NotAuthenticated("No access token available".to_string()))
    }

    /// Refresh access token using refresh token
    pub async fn refresh_access_token(&self) -> Result<()> {
        let tokens_str = self.db.get_setting("spotify_tokens").await?
            .ok_or_else(|| crate::Error::NotAuthenticated("No refresh token stored".to_string()))?;
        
        let mut tokens: StoredTokens = serde_json::from_str(&tokens_str)?;

        let token_result = self.client
            .exchange_refresh_token(&RefreshToken::new(tokens.refresh_token.clone()))
            .request_async(&self.http_client)
            .await
            .map_err(|e| crate::Error::AuthFailed(e.to_string()))?;

        tokens.access_token = token_result.access_token().secret().to_string();
        if let Some(new_refresh) = token_result.refresh_token() {
            tokens.refresh_token = new_refresh.secret().to_string();
        }
        if let Some(expires_in) = token_result.expires_in() {
            tokens.expires_at = Utc::now() + chrono::Duration::from_std(expires_in).unwrap();
        }
        if let Some(scopes) = token_result.scopes() {
            tokens.scopes = scopes.iter().map(|s| s.to_string()).collect();
        }

        self.db.set_setting("spotify_tokens", &serde_json::to_string(&tokens)?).await?;

        let mut state = self.state.lock().await;
        state.expires_at = Some(tokens.expires_at);
        state.scopes = tokens.scopes;

        Ok(())
    }

    /// Load tokens from storage on startup
    async fn load_tokens(&self) -> Result<()> {
        let tokens_str = self.db.get_setting("spotify_tokens").await?;
        if let Some(tokens_str) = tokens_str {
            let tokens: StoredTokens = serde_json::from_str(&tokens_str)?;
            
            // Check if token is still valid (with 5 min buffer)
            if Utc::now() < tokens.expires_at - chrono::Duration::minutes(5) {
                let user = self.fetch_user_profile(&tokens.access_token).await?;
                
                let mut state = self.state.lock().await;
                state.authenticated = true;
                state.user_id = Some(user.id);
                state.display_name = user.display_name;
                state.email = user.email;
                state.product = user.product;
                state.expires_at = Some(tokens.expires_at);
                state.scopes = tokens.scopes;
            } else {
                // Token expired, try to refresh
                drop(tokens);
                self.refresh_access_token().await?;
            }
        }
        Ok(())
    }

    /// Logout and clear stored tokens
    pub async fn logout(&self) -> Result<()> {
        self.db.set_setting("spotify_tokens", "").await?;
        
        let mut state = self.state.lock().await;
        *state = SpotifyAuthState::default();
        
        Ok(())
    }

    /// Check if user has premium
    pub async fn is_premium(&self) -> Result<bool> {
        let state = self.get_status().await;
        Ok(state.product.as_deref() == Some("premium"))
    }
}