//! Extension system using QuickJS sandbox

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::collections::HashMap;
use rquickjs::{Context, Runtime, Value, Function, Object, Ctx};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use tokio::sync::RwLock;
use crate::Result;
use crate::database::{Database, Extension as DbExtension};

/// Extension manifest (similar to Revera/Mornye)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub version_code: Option<u32>,
    pub api_version: Option<u32>,
    pub author: String,
    pub description: String,
    pub homepage: Option<String>,
    pub main: Option<String>, // Default: "main.js"
    pub actions: Vec<ExtensionAction>,
    pub settings: Vec<ExtensionSetting>,
    pub replaces: Option<Vec<String>>,
    pub conflicts_with: Option<Vec<String>>,
    pub icon: Option<String>,
    pub category: Option<String>,
    pub tags: Option<Vec<String>>,
    pub min_app_version: Option<String>,
    pub changelog: Option<String>,
    pub ui: Option<JsonValue>,
    pub welcome: Option<JsonValue>,
    pub translations: Option<HashMap<String, JsonValue>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionAction {
    pub name: String,
    pub why: String,
    pub hosts: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionSetting {
    pub key: String,
    #[serde(rename = "type")]
    pub setting_type: String, // "text", "secret", "toggle", "number", "choice", "button"
    pub label: String,
    pub description: Option<String>,
    pub default: Option<JsonValue>,
    pub options: Option<Vec<String>>,
    pub section: Option<String>, // "playback", "downloads"
    pub role: Option<String>, // "quality"
    pub per_network: Option<bool>,
}

/// Extension info for UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub enabled: bool,
    pub actions: Vec<ExtensionAction>,
    pub settings: Vec<ExtensionSetting>,
    pub installed_at: String,
    pub updated_at: String,
    pub error: Option<String>,
}

/// Extension settings values
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionSettings {
    pub values: HashMap<String, JsonValue>,
}

/// Extension host managing the JS sandbox
pub struct ExtensionHost {
    runtime: Arc<Runtime>,
    extensions_dir: PathBuf,
    db: Arc<Database>,
    loaded_extensions: Arc<RwLock<HashMap<String, LoadedExtension>>>,
}

struct LoadedExtension {
    manifest: ExtensionManifest,
    context: Context,
    enabled: bool,
    settings: HashMap<String, JsonValue>,
}

impl ExtensionHost {
    pub async fn new(db: Arc<Database>, app_data_dir: &Path) -> Result<Self> {
        let extensions_dir = app_data_dir.join("extensions");
        std::fs::create_dir_all(&extensions_dir)?;

        let runtime = Runtime::new()?;
        let db = db;

        Ok(Self {
            runtime: Arc::new(runtime),
            extensions_dir,
            db,
            loaded_extensions: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    pub async fn load_all(&self) -> Result<()> {
        let entries = std::fs::read_dir(&self.extensions_dir)?;
        for entry in entries.flatten() {
            if entry.file_type()?.is_dir() {
                let ext_path = entry.path();
                if let Err(e) = self.load_extension(&ext_path).await {
                    tracing::error!("Failed to load extension {:?}: {}", ext_path, e);
                }
            }
        }
        Ok(())
    }

    pub async fn load_extension(&self, path: &Path) -> Result<ExtensionInfo> {
        let manifest_path = path.join("manifest.json");
        let manifest_content = std::fs::read_to_string(&manifest_path)?;
        let manifest: ExtensionManifest = serde_json::from_str(&manifest_content)?;

        let main_file = manifest.main.as_deref().unwrap_or("main.js");
        let script_path = path.join(main_file);
        let script = std::fs::read_to_string(&script_path)?;

        // Create JS context (rquickjs 0.9: Context::full is synchronous)
        let context = Context::full(&self.runtime)?;

        // Set up globals (Context::with is synchronous too)
        context.with(|ctx| {
            // `Ctx` is not `Copy`, and `setup_globals` takes it by value, so
            // hand it a clone and keep the original for the script eval.
            Self::setup_globals(ctx.clone(), &manifest)
                .and_then(|()| ctx.eval::<(), _>(script.as_str()).map_err(Into::into))
                .unwrap_or_else(|e| tracing::error!("Extension init failed: {}", e));
        });

        // Register hooks
        let mut loaded = self.loaded_extensions.write().await;
        loaded.insert(manifest.id.clone(), LoadedExtension {
            manifest: manifest.clone(),
            context,
            enabled: true,
            settings: HashMap::new(),
        });

        // Save to database
        let db_ext = DbExtension {
            id: manifest.id.clone(),
            name: manifest.name.clone(),
            version: manifest.version.clone(),
            description: manifest.description.clone(),
            author: manifest.author.clone(),
            manifest: manifest_content,
            enabled: true,
            installed_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        self.db.insert_extension(&db_ext).await?;

        Ok(ExtensionInfo {
            id: manifest.id,
            name: manifest.name,
            version: manifest.version,
            description: manifest.description,
            author: manifest.author,
            enabled: true,
            actions: manifest.actions,
            settings: manifest.settings,
            installed_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
            error: None,
        })
    }

    fn setup_globals(ctx: Ctx<'_>, manifest: &ExtensionManifest) -> rquickjs::Result<()> {
        let globals = ctx.globals();

        // myspoti object
        let myspoti = Object::new(ctx.clone())?;

        // myspoti.provide(hook_name, fn)
        let provide = Function::new(ctx.clone(), move |_ctx: Ctx, hook_name: String, func: Function| {
            // Store hook for later invocation
            Ok::<_, rquickjs::Error>(())
        })?;
        myspoti.set("provide", provide)?;

        // myspoti.on(event_name, fn)
        let on = Function::new(ctx.clone(), move |_ctx: Ctx, event: String, func: Function| {
            Ok::<_, rquickjs::Error>(())
        })?;
        myspoti.set("on", on)?;

        // myspoti.http
        // NOTE: rquickjs has no bridge to serde_json::Value, so JS values cross
        // the boundary as JSON strings. `Value::new_null` is the QuickJS null.
        let http = Object::new(ctx.clone())?;
        let http_get = Function::new(ctx.clone(), |ctx, url: String| {
            tracing::debug!("[ext] http.get {}", url);
            Ok::<_, rquickjs::Error>(Value::new_null(ctx))
        })?;
        http.set("get", http_get)?;
        let http_post = Function::new(ctx.clone(), |ctx, url: String, body: String| {
            // body arrives as a JSON string; parse it on the Rust side if needed
            let _ = serde_json::from_str::<JsonValue>(&body);
            Ok::<_, rquickjs::Error>(Value::new_null(ctx))
        })?;
        http.set("post", http_post)?;
        myspoti.set("http", http)?;

        // myspoti.settings
        let settings = Object::new(ctx.clone())?;
        let settings_get = Function::new(ctx.clone(), |ctx, key: String| {
            Ok::<_, rquickjs::Error>(Value::new_null(ctx))
        })?;
        settings.set("get", settings_get)?;
        myspoti.set("settings", settings)?;

        // myspoti.storage
        let storage = Object::new(ctx.clone())?;
        let storage_get = Function::new(ctx.clone(), |ctx, key: String| {
            Ok::<_, rquickjs::Error>(Value::new_null(ctx))
        })?;
        storage.set("get", storage_get)?;
        let storage_set = Function::new(ctx.clone(), |_ctx: Ctx, key: String, value: String| {
            Ok::<_, rquickjs::Error>(())
        })?;
        storage.set("set", storage_set)?;
        let storage_remove = Function::new(ctx.clone(), |_ctx: Ctx, key: String| {
            Ok::<_, rquickjs::Error>(())
        })?;
        storage.set("remove", storage_remove)?;
        myspoti.set("storage", storage)?;

        // myspoti.log
        let log = Function::new(ctx.clone(), |_ctx: Ctx, level: String, message: String| {
            tracing::info!("[ext:{}] {}", level, message);
            Ok::<_, rquickjs::Error>(())
        })?;
        myspoti.set("log", log)?;

        // myspoti.notify
        let notify = Function::new(ctx.clone(), |_ctx: Ctx, message: String| {
            Ok::<_, rquickjs::Error>(())
        })?;
        myspoti.set("notify", notify)?;

        // myspoti.query
        let query = Function::new(ctx.clone(), |_ctx: Ctx, params: HashMap<String, String>| {
            let query_string = params.into_iter()
                .map(|(k, v)| format!("{}={}", k, url::form_urlencoded::byte_serialize(v.as_bytes()).collect::<String>()))
                .collect::<Vec<_>>()
                .join("&");
            Ok::<_, rquickjs::Error>(query_string)
        })?;
        myspoti.set("query", query)?;

        // myspoti.auth
        let auth = Object::new(ctx.clone())?;
        let auth_open = Function::new(ctx.clone(), |ctx, options: String| {
            let _ = serde_json::from_str::<JsonValue>(&options);
            Ok::<_, rquickjs::Error>(Value::new_null(ctx))
        })?;
        auth.set("open", auth_open)?;
        myspoti.set("auth", auth)?;

        // myspoti.page
        let page = Object::new(ctx.clone())?;
        let page_post = Function::new(ctx.clone(), |_ctx: Ctx, data: String| {
            let _ = serde_json::from_str::<JsonValue>(&data);
            Ok::<_, rquickjs::Error>(())
        })?;
        page.set("post", page_post)?;
        myspoti.set("page", page)?;

        // myspoti.ui
        let ui = Object::new(ctx.clone())?;
        let ui_refresh = Function::new(ctx.clone(), |_ctx: Ctx, area: String| {
            Ok::<_, rquickjs::Error>(())
        })?;
        ui.set("refresh", ui_refresh)?;
        myspoti.set("ui", ui)?;

        // myspoti.work
        let work = Object::new(ctx.clone())?;
        let work_when_online = Function::new(ctx.clone(), |_ctx: Ctx| {
            Ok::<_, rquickjs::Error>(())
        })?;
        work.set("whenOnline", work_when_online)?;
        myspoti.set("work", work)?;

        // myspoti.locale
        myspoti.set("locale", "en-US")?;

        // myspoti.features
        let features = vec!["settings.section", "audio.manifest", "audio.ahead", "audio.expires", "audio.quality", "results", "status"];
        myspoti.set("features", features)?;

        globals.set("myspoti", myspoti)?;

        // registerExtension function
        let register_extension = Function::new(ctx.clone(), |_ctx: Ctx, exports: Object| {
            // Called by extension to register its hooks
            Ok::<_, rquickjs::Error>(())
        })?;
        globals.set("registerExtension", register_extension)?;

        Ok(())
    }

    pub async fn list(&self) -> Result<Vec<ExtensionInfo>> {
        let loaded = self.loaded_extensions.read().await;
        let mut infos = Vec::new();
        for (id, ext) in loaded.iter() {
            let db_ext = self.db.get_extensions().await?
                .into_iter()
                .find(|e| e.id == *id);
            
            infos.push(ExtensionInfo {
                id: id.clone(),
                name: ext.manifest.name.clone(),
                version: ext.manifest.version.clone(),
                description: ext.manifest.description.clone(),
                author: ext.manifest.author.clone(),
                enabled: ext.enabled,
                actions: ext.manifest.actions.clone(),
                settings: ext.manifest.settings.clone(),
                installed_at: db_ext.as_ref().map(|e| e.installed_at.to_rfc3339()).unwrap_or_default(),
                updated_at: db_ext.as_ref().map(|e| e.updated_at.to_rfc3339()).unwrap_or_default(),
                error: None,
            });
        }
        Ok(infos)
    }

    pub async fn install(&self, path: &str) -> Result<ExtensionInfo> {
        let source = PathBuf::from(path);
        let dest = self.extensions_dir.join(source.file_name().unwrap());
        
        // Copy extension directory
        copy_dir_all(&source, &dest)?;
        
        // Load and validate
        self.load_extension(&dest).await
    }

    pub async fn uninstall(&self, id: &str) -> Result<()> {
        let mut loaded = self.loaded_extensions.write().await;
        if let Some(ext) = loaded.remove(id) {
            // Remove directory
            let ext_dir = self.extensions_dir.join(&ext.manifest.id);
            if ext_dir.exists() {
                std::fs::remove_dir_all(ext_dir)?;
            }
            // Remove from database
            self.db.delete_extension(id).await?;
        }
        Ok(())
    }

    pub async fn enable(&self, id: &str) -> Result<()> {
        let mut loaded = self.loaded_extensions.write().await;
        if let Some(ext) = loaded.get_mut(id) {
            ext.enabled = true;
            // Update database
            // TODO: update db
        }
        Ok(())
    }

    pub async fn disable(&self, id: &str) -> Result<()> {
        let mut loaded = self.loaded_extensions.write().await;
        if let Some(ext) = loaded.get_mut(id) {
            ext.enabled = false;
        }
        Ok(())
    }

    pub async fn get_settings(&self, id: &str) -> Result<ExtensionSettings> {
        let loaded = self.loaded_extensions.read().await;
        if let Some(ext) = loaded.get(id) {
            Ok(ExtensionSettings { values: ext.settings.clone() })
        } else {
            Err(crate::Error::ExtensionNotFound(id.to_string()))
        }
    }

    pub async fn update_settings(&self, id: &str, settings: ExtensionSettings) -> Result<()> {
        let mut loaded = self.loaded_extensions.write().await;
        if let Some(ext) = loaded.get_mut(id) {
            ext.settings = settings.values;
        }
        Ok(())
    }
}

fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir_all(&entry.path(), &dst.join(entry.file_name()))?;
        } else {
            std::fs::copy(entry.path(), dst.join(entry.file_name()))?;
        }
    }
    Ok(())
}