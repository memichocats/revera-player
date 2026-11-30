//! Mornye sidecar process management

use std::sync::Arc;
use std::process::Stdio;
use tokio::process::Command;
use std::path::PathBuf;
use tokio::sync::Mutex;
use tokio::process::Child;
use tauri::{AppHandle, Manager};
use serde::{Deserialize, Serialize};
use std::io::Write;
use crate::Result;
use which::which;

/// Sidecar status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SidecarStatus {
    pub running: bool,
    pub pid: Option<u32>,
    pub port: u16,
    pub url: String,
    pub health: Option<String>,
    pub error: Option<String>,
}

/// Mornye sidecar manager
pub struct MornyeSidecar {
    port: u16,
    process: Arc<Mutex<Option<Child>>>,
    mornye_path: Arc<Mutex<Option<PathBuf>>>,
}

impl MornyeSidecar {
    pub fn new(port: u16) -> Self {
        Self {
            port,
            process: Arc::new(Mutex::new(None)),
            mornye_path: Arc::new(Mutex::new(None)),
        }
    }

    /// Start Mornye sidecar
    pub async fn start(&self, app: &AppHandle) -> Result<()> {
        let mut process_guard = self.process.lock().await;
        
        if process_guard.is_some() {
            return Ok(()); // Already running
        }

        // Find or download Mornye executable
        let mornye_exe = self.find_or_install_mornye(app).await?;
        
        let child = Command::new(&mornye_exe)
            .args(["--web", "--port", &self.port.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()?;

        *process_guard = Some(child);
        
        // Store path for later use
        *self.mornye_path.lock().await = Some(mornye_exe);

        // Wait for server to be ready
        self.wait_ready().await?;
        
        Ok(())
    }

    /// Stop Mornye sidecar
    pub async fn stop(&self) -> Result<()> {
        let mut process_guard = self.process.lock().await;
        if let Some(mut child) = process_guard.take() {
            child.kill().await.ok();
        }
        Ok(())
    }

    /// Get sidecar status
    pub async fn get_status(&self) -> Result<SidecarStatus> {
        let process_guard = self.process.lock().await;
        let running = process_guard.is_some();
        
        let (pid, health, error) = if running {
            let client = reqwest::Client::new();
            let url = format!("http://127.0.0.1:{}/api/v1/info", self.port);
            match client.get(&url).timeout(std::time::Duration::from_secs(2)).send().await {
                Ok(resp) if resp.status().is_success() => {
                    let json: serde_json::Value = resp.json().await.unwrap_or_default();
                    (process_guard.as_ref().and_then(|c| c.id()), Some("healthy".to_string()), None)
                }
                Ok(resp) => {
                    (process_guard.as_ref().and_then(|c| c.id()), Some("unhealthy".to_string()), Some(format!("HTTP {}", resp.status())))
                }
                Err(e) => {
                    (process_guard.as_ref().and_then(|c| c.id()), Some("unreachable".to_string()), Some(e.to_string()))
                }
            }
        } else {
            (None, None, None)
        };

        Ok(SidecarStatus {
            running,
            pid,
            port: self.port,
            url: format!("http://127.0.0.1:{}", self.port),
            health,
            error,
        })
    }

    /// Find Mornye executable or install it
    async fn find_or_install_mornye(&self, app: &AppHandle) -> Result<PathBuf> {
        // 1. Check if already cached
        if let Some(path) = self.mornye_path.lock().await.as_ref() {
            if path.exists() {
                return Ok(path.clone());
            }
        }

        // 2. Check PATH
        if let Ok(path) = which("mornye") {
            return Ok(path);
        }

        // 3. Check bundled resources
        if let Ok(resource_dir) = app.path().resource_dir() {
            let bundled = resource_dir.join("bin").join(if cfg!(windows) { "mornye.exe" } else { "mornye" });
            if bundled.exists() {
                return Ok(bundled);
            }
        }

        // 4. Check app data dir
        let app_dir = app.path().app_data_dir()?;
        let local_bin = app_dir.join("bin").join(if cfg!(windows) { "mornye.exe" } else { "mornye" });
        if local_bin.exists() {
            return Ok(local_bin);
        }

        // 5. Download Mornye
        self.download_mornye(&local_bin).await?;
        Ok(local_bin)
    }

    /// Download Mornye binary
    async fn download_mornye(&self, dest: &PathBuf) -> Result<()> {
        use reqwest::Client;

        let client = Client::new();
        
        // Get latest release from GitHub
        let releases_url = "https://api.github.com/repos/mornyeapp/Mornye-Python/releases/latest";
        let release: serde_json::Value = client.get(releases_url)
            .header("User-Agent", "Revera-Player")
            .send().await?
            .json().await?;

        // Find asset for current platform
        let asset_name = if cfg!(windows) {
            "Mornye-Windows.exe"
        } else if cfg!(target_os = "macos") {
            if cfg!(target_arch = "aarch64") {
                "Mornye-macOS-arm64"
            } else {
                "Mornye-macOS-x86_64"
            }
        } else if cfg!(target_arch = "aarch64") {
            "Mornye-Linux-arm64"
        } else {
            "Mornye-Linux-x86_64"
        };

        let download_url = release["assets"]
            .as_array()
            .and_then(|assets| assets.iter().find(|a| a["name"].as_str() == Some(asset_name)))
            .and_then(|a| a["browser_download_url"].as_str())
            .ok_or_else(|| crate::Error::SidecarStartFailed(format!("No asset found for {}", asset_name)))?;

        // Download
        let response = client.get(download_url).send().await?;
        let bytes = response.bytes().await?;
        
        // Write the file off the async runtime: sync I/O here would block the executor.
        let dest_owned = dest.to_path_buf();
        let bytes_owned = bytes.to_vec();
        tokio::task::spawn_blocking(move || -> Result<()> {
            if let Some(parent) = dest_owned.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut file = std::fs::File::create(&dest_owned)?;
            file.write_all(&bytes_owned)?;
            file.flush()?;

            // Make executable on Unix
            #[cfg(not(windows))]
            {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = std::fs::metadata(&dest_owned)?.permissions();
                perms.set_mode(0o755);
                std::fs::set_permissions(&dest_owned, perms)?;
            }
            Ok(())
        })
        .await
        .map_err(|e| crate::Error::Unknown(format!("join error: {}", e)))??;

        Ok(())
    }

    /// Wait for Mornye server to be ready
    async fn wait_ready(&self) -> Result<()> {
        let client = reqwest::Client::new();
        let url = format!("http://127.0.0.1:{}/api/v1/info", self.port);
        
        for attempt in 0..30 {
            if let Ok(resp) = client.get(&url).timeout(std::time::Duration::from_secs(1)).send().await {
                if resp.status().is_success() {
                    return Ok(());
                }
            }
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        }
        
        Err(crate::Error::SidecarStartFailed("Mornye server didn't start in time".to_string()))
    }

    /// Get the base URL for API calls
    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }
}