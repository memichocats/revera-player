//! Mornye REST API client

use std::sync::Arc;
use reqwest::{Client, header::{HeaderMap, HeaderValue, COOKIE, CONTENT_TYPE}};
use url::form_urlencoded::byte_serialize;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use crate::Result;
use std::time::Duration;

/// Mornye client configuration
#[derive(Debug, Clone)]
pub struct MornyeConfig {
    pub base_url: String,
    pub token: Option<String>,
    pub timeout: Duration,
}

impl Default for MornyeConfig {
    fn default() -> Self {
        Self {
            base_url: "http://127.0.0.1:8000/api/v1".to_string(),
            token: None,
            timeout: Duration::from_secs(30),
        }
    }
}

/// Mornye client
#[derive(Debug, Clone)]
pub struct MornyeClient {
    client: Client,
    config: MornyeConfig,
}

impl MornyeClient {
    pub fn new(base_url: String) -> Self {
        let config = MornyeConfig {
            base_url,
            ..Default::default()
        };
        
        let client = Client::builder()
            .timeout(config.timeout)
            .build()
            .expect("Failed to create HTTP client");

        Self { client, config }
    }

    fn build_headers(&self) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        if let Some(token) = &self.config.token {
            headers.insert(COOKIE, HeaderValue::from_str(&format!("token={}", token)).unwrap());
        }
        headers
    }

    // ==================== Info ====================
    
    pub async fn get_info(&self) -> Result<Value> {
        self.get("/info").await
    }

    // ==================== Search ====================
    
    pub async fn search_spotify(&self, query: String) -> Result<Value> {
        let url = format!(
            "{}/search?q={}",
            self.config.base_url,
            byte_serialize(query.as_bytes()).collect::<String>()
        );
        self.client.get(&url).headers(self.build_headers()).send().await?.json().await.map_err(Into::into)
    }

    // ==================== Resolve ====================
    
    pub async fn resolve_url(&self, url: String) -> Result<Value> {
        self.post("/resolve", json!({ "url": url })).await
    }

    // ==================== Downloads ====================
    
    pub async fn download(&self, url: String, quality: String) -> Result<String> {
        let response: Value = self.post("/downloads", json!({
            "url": url,
            "quality": quality
        })).await?;
        
        response.get("id")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| crate::Error::DownloadFailed("No job ID returned".to_string()))
    }

    pub async fn poll_job(&self, job_id: String) -> Result<MornyeDownloadJob> {
        let url = format!("{}/downloads/{}", self.config.base_url, job_id);
        let response = self.client.get(&url).headers(self.build_headers()).send().await?;
        response.json().await.map_err(Into::into)
    }

    pub async fn get_downloads(&self) -> Result<Vec<MornyeDownloadJob>> {
        let response: Value = self.get("/downloads").await?;
        response.get("jobs")
            .and_then(|v| v.as_array())
            .map(|arr| arr.iter().filter_map(|v| serde_json::from_value::<MornyeDownloadJob>(v.clone()).ok()).collect::<Vec<_>>())
            .unwrap_or_default()
            .pipe(Ok)
    }

    pub async fn get_history(&self, limit: Option<u32>, offset: Option<u32>) -> Result<Value> {
        let mut query = Vec::new();
        if let Some(l) = limit { query.push(("limit", l.to_string())); }
        if let Some(o) = offset { query.push(("offset", o.to_string())); }
        
        let url = if query.is_empty() {
            format!("{}/history", self.config.base_url)
        } else {
            format!("{}/history?{}", self.config.base_url, query.iter().map(|(k,v)| format!("{}={}", k, v)).collect::<Vec<_>>().join("&"))
        };
        
        self.client.get(&url).headers(self.build_headers()).send().await?.json().await.map_err(Into::into)
    }

    pub async fn get_stats(&self, year: Option<i32>, days: Option<u32>, top: Option<u32>) -> Result<Value> {
        let mut query = Vec::new();
        if let Some(y) = year { query.push(("year", y.to_string())); }
        if let Some(d) = days { query.push(("days", d.to_string())); }
        if let Some(t) = top { query.push(("top", t.to_string())); }
        
        let url = if query.is_empty() {
            format!("{}/stats", self.config.base_url)
        } else {
            format!("{}/stats?{}", self.config.base_url, query.iter().map(|(k,v)| format!("{}={}", k, v)).collect::<Vec<_>>().join("&"))
        };
        
        self.client.get(&url).headers(self.build_headers()).send().await?.json().await.map_err(Into::into)
    }

    // ==================== CSV ====================
    
    pub async fn resolve_csv(&self, content: String, name: String) -> Result<Value> {
        self.post("/csv/resolve", json!({
            "content": content,
            "name": name
        })).await
    }

    // ==================== Library ====================
    
    pub async fn scan_library(&self, path: String) -> Result<Value> {
        self.post("/library/scan", json!({ "path": path })).await
    }

    pub async fn find_duplicates(&self, path: String, match_type: Option<String>, export_db: Option<bool>) -> Result<Value> {
        let mut body = json!({ "path": path });
        if let Some(m) = match_type { body["match"] = json!(m); }
        if let Some(e) = export_db { body["export_db"] = json!(e); }
        self.post("/library/duplicates", body).await
    }

    // ==================== Subscriptions ====================
    
    pub async fn get_subscriptions(&self) -> Result<Value> {
        self.get("/subscriptions").await
    }

    pub async fn add_subscription(&self, artist_id: String) -> Result<Value> {
        self.post("/subscriptions", json!({ "artist_id": artist_id })).await
    }

    pub async fn remove_subscription(&self, id: String) -> Result<()> {
        let url = format!("{}/subscriptions/{}", self.config.base_url, id);
        self.client.delete(&url).headers(self.build_headers()).send().await?;
        Ok(())
    }

    pub async fn check_subscriptions(&self) -> Result<Value> {
        self.post("/subscriptions/check", json!({})).await
    }

    // ==================== Extensions ====================
    
    pub async fn get_extensions(&self) -> Result<Value> {
        self.get("/extensions").await
    }

    // ==================== Private helpers ====================
    
    async fn get(&self, path: &str) -> Result<Value> {
        let url = format!("{}{}", self.config.base_url, path);
        let response = self.client.get(&url).headers(self.build_headers()).send().await?;
        
        if !response.status().is_success() {
            return Err(crate::Error::Http(response.error_for_status().unwrap_err()));
        }

        response.json().await.map_err(Into::into)
    }

    async fn post(&self, path: &str, body: Value) -> Result<Value> {
        let url = format!("{}{}", self.config.base_url, path);
        let response = self.client.post(&url).headers(self.build_headers()).json(&body).send().await?;
        
        if !response.status().is_success() {
            let err_text = response.text().await.unwrap_or_default();
            return Err(crate::Error::Http(response.error_for_status().unwrap_err()));
        }
        
        response.json().await.map_err(Into::into)
    }
}

/// Download job status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MornyeDownloadJob {
    pub id: String,
    pub status: String, // "queued", "running", "completed", "failed"
    pub progress: Option<f32>,
    pub tracks_total: u32,
    pub tracks_done: u32,
    pub created_at: String,
    pub completed_at: Option<String>,
    pub tracks: Option<Vec<MornyeTrackResult>>,
    pub error: Option<String>,
}

/// Track result from download
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MornyeTrackResult {
    pub title: String,
    pub artist: String,
    pub file_path: String,
    pub quality: String,
    pub provider: String,
    pub size: Option<u64>,
    pub bit_depth: Option<u32>,
    pub sample_rate: Option<u32>,
}

// Helper trait for Option piping
trait Pipe<T> {
    fn pipe<F, U>(self, f: F) -> U where F: FnOnce(T) -> U;
}

impl<T> Pipe<T> for Option<T> {
    fn pipe<F, U>(self, f: F) -> U where F: FnOnce(T) -> U {
        self.map(f).expect("Pipe on None")
    }
}