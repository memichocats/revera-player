//! Playback controller - manages queue, playback state

use std::sync::Arc;
use std::collections::VecDeque;
use tokio::sync::{Mutex, RwLock, mpsc};
use serde::{Deserialize, Serialize};
use crate::Result;
use crate::audio::{AudioEngine, PlaybackState, RepeatMode};
use crate::library::{LibraryManager, Track};
use crate::settings::Settings;
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Queue item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueItem {
    pub id: String,
    pub track_id: String,
    pub title: String,
    pub artists: String,
    pub album: Option<String>,
    pub cover_url: Option<String>,
    pub duration_ms: u64,
    pub source: String, // "spotify", "local", "mornye", "ytmusic"
    pub source_uri: Option<String>,
    pub local_path: Option<String>,
    pub added_at: DateTime<Utc>,
}

/// Playback controller
pub struct PlaybackController {
    audio: Arc<AudioEngine>,
    library: Arc<LibraryManager>,
    settings: Arc<Settings>,
    
    // Queue management
    queue: Arc<Mutex<VecDeque<QueueItem>>>,
    current_index: Arc<Mutex<Option<usize>>>,
    history: Arc<Mutex<VecDeque<QueueItem>>>,
    
    // State
    repeat_mode: Arc<RwLock<RepeatMode>>,
    shuffle: Arc<RwLock<bool>>,
    shuffle_indices: Arc<Mutex<Vec<usize>>>,
    
    // Events
    event_tx: mpsc::UnboundedSender<PlaybackEvent>,
    event_rx: Arc<Mutex<Option<mpsc::UnboundedReceiver<PlaybackEvent>>>>,
}

/// Playback events for UI updates
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum PlaybackEvent {
    TrackChanged { track: Option<QueueItem> },
    Progress { position_ms: u64, duration_ms: u64 },
    StateChanged { playing: bool },
    VolumeChanged { volume: f32 },
    QueueChanged { queue: Vec<QueueItem> },
    RepeatChanged { mode: RepeatMode },
    ShuffleChanged { enabled: bool },
    Error { message: String },
}

impl PlaybackController {
    pub fn new(audio: Arc<AudioEngine>, library: Arc<LibraryManager>, settings: Arc<Settings>) -> Self {
        let (event_tx, event_rx) = mpsc::unbounded_channel();
        
        Self {
            audio,
            library,
            settings,
            queue: Arc::new(Mutex::new(VecDeque::new())),
            current_index: Arc::new(Mutex::new(None)),
            history: Arc::new(Mutex::new(VecDeque::with_capacity(100))),
            repeat_mode: Arc::new(RwLock::new(RepeatMode::Off)),
            shuffle: Arc::new(RwLock::new(false)),
            shuffle_indices: Arc::new(Mutex::new(Vec::new())),
            event_tx,
            event_rx: Arc::new(Mutex::new(Some(event_rx))),
        }
    }

    pub async fn play(&self, track_id: Option<String>, context_uri: Option<String>) -> Result<()> {
        if let Some(id) = track_id {
            // Find track in queue or load new
            if let Some(index) = self.find_in_queue(&id) {
                self.play_at_index(index).await?;
            } else if let Some(uri) = context_uri {
                // Load context (playlist/album) and play track
                self.load_context(&uri, Some(&id)).await?;
            }
        } else if let Some(uri) = context_uri {
            // Play context from start
            self.load_context(&uri, None).await?;
        } else {
            // Resume current
            self.resume().await?;
        }
        Ok(())
    }

    async fn play_at_index(&self, index: usize) -> Result<()> {
        let mut queue = self.queue.lock().await;
        if index >= queue.len() {
            return Err(crate::Error::InvalidState("Index out of bounds".to_string()));
        }
        
        let item = queue[index].clone();
        *self.current_index.lock().await = Some(index);
        
        // Play the track
        self.play_item(&item).await?;
        
        // Add to history
        self.history.lock().await.push_back(item.clone());
        
        // Emit event
        let _ = self.event_tx.send(PlaybackEvent::TrackChanged { track: Some(item) });
        
        Ok(())
    }

    async fn play_item(&self, item: &QueueItem) -> Result<()> {
        // Determine source and play
        if let Some(path) = &item.local_path {
            // Play local file
            self.audio.play_file(std::path::Path::new(path))?;
        } else if let Some(uri) = &item.source_uri {
            if uri.starts_with("http") {
                // Play HTTP stream
                self.audio.play_url(uri).await?;
            } else if uri.starts_with("spotify:") {
                // Would need Spotify Connect or Web Player integration
                // For now, fallback to local or Mornye
            }
        }
        
        Ok(())
    }

    async fn load_context(&self, context_uri: &str, track_id: Option<&str>) -> Result<()> {
        // Load playlist/album tracks into queue
        // This would fetch from Spotify/YTMusic/Local
        Ok(())
    }

    fn find_in_queue(&self, track_id: &str) -> Option<usize> {
        // Would need to lock queue - simplified
        None
    }

    pub async fn pause(&self) -> Result<()> {
        self.audio.pause();
        let _ = self.event_tx.send(PlaybackEvent::StateChanged { playing: false });
        Ok(())
    }

    pub async fn resume(&self) -> Result<()> {
        self.audio.resume();
        let _ = self.event_tx.send(PlaybackEvent::StateChanged { playing: true });
        Ok(())
    }

    pub async fn stop(&self) -> Result<()> {
        self.audio.stop();
        *self.current_index.lock().await = None;
        let _ = self.event_tx.send(PlaybackEvent::TrackChanged { track: None });
        let _ = self.event_tx.send(PlaybackEvent::StateChanged { playing: false });
        Ok(())
    }

    pub async fn next(&self) -> Result<()> {
        let queue = self.queue.lock().await;
        let current = *self.current_index.lock().await;
        
        if queue.is_empty() {
            return Ok(());
        }
        
        let next_index = if let Some(idx) = current {
            let shuffle = *self.shuffle.read().await;
            let repeat = *self.repeat_mode.read().await;
            
            if shuffle {
                // Get next from shuffle indices
                let mut shuffle_indices = self.shuffle_indices.lock().await;
                if let Some(pos) = shuffle_indices.iter().position(|&i| i == idx) {
                    if pos + 1 < shuffle_indices.len() {
                        shuffle_indices[pos + 1]
                    } else if repeat == RepeatMode::All {
                        shuffle_indices[0]
                    } else {
                        return Ok(()); // End of queue
                    }
                } else {
                    idx + 1
                }
            } else {
                if idx + 1 < queue.len() {
                    idx + 1
                } else if repeat == RepeatMode::All {
                    0
                } else {
                    return Ok(()); // End of queue
                }
            }
        } else {
            0
        };
        
        drop(queue);
        self.play_at_index(next_index).await
    }

    pub async fn previous(&self) -> Result<()> {
        let queue = self.queue.lock().await;
        let current = *self.current_index.lock().await;
        
        if queue.is_empty() {
            return Ok(());
        }
        
        let prev_index = if let Some(idx) = current {
            let shuffle = *self.shuffle.read().await;
            
            if shuffle {
                let mut shuffle_indices = self.shuffle_indices.lock().await;
                if let Some(pos) = shuffle_indices.iter().position(|&i| i == idx) {
                    if pos > 0 {
                        shuffle_indices[pos - 1]
                    } else {
                        shuffle_indices.last().copied().unwrap_or(0)
                    }
                } else {
                    idx.saturating_sub(1)
                }
            } else {
                if idx > 0 {
                    idx - 1
                } else {
                    queue.len() - 1
                }
            }
        } else {
            queue.len() - 1
        };
        
        drop(queue);
        self.play_at_index(prev_index).await
    }

    pub async fn seek(&self, position_ms: u64) -> Result<()> {
        self.audio.seek(position_ms)?;
        Ok(())
    }

    pub async fn set_volume(&self, volume: f32) -> Result<()> {
        self.audio.set_volume(volume);
        let _ = self.event_tx.send(PlaybackEvent::VolumeChanged { volume });
        Ok(())
    }

    pub async fn set_repeat(&self, mode: RepeatMode) -> Result<()> {
        *self.repeat_mode.write().await = mode;
        let _ = self.event_tx.send(PlaybackEvent::RepeatChanged { mode });
        Ok(())
    }

    pub async fn set_shuffle(&self, enabled: bool) -> Result<()> {
        *self.shuffle.write().await = enabled;
        
        if enabled {
            // Generate shuffle indices
            let queue = self.queue.lock().await;
            let mut indices: Vec<usize> = (0..queue.len()).collect();
            use rand::seq::SliceRandom;
            indices.shuffle(&mut rand::thread_rng());
            *self.shuffle_indices.lock().await = indices;
        } else {
            self.shuffle_indices.lock().await.clear();
        }
        
        let _ = self.event_tx.send(PlaybackEvent::ShuffleChanged { enabled });
        Ok(())
    }

    pub async fn get_queue(&self) -> Result<Vec<QueueItem>> {
        let queue = self.queue.lock().await;
        Ok(queue.iter().cloned().collect())
    }

    pub async fn add_to_queue(&self, track_uri: String, position: Option<usize>) -> Result<()> {
        // Parse track URI and add to queue
        // Simplified
        Ok(())
    }

    pub async fn remove_from_queue(&self, index: usize) -> Result<()> {
        let mut queue = self.queue.lock().await;
        if index < queue.len() {
            queue.remove(index);
            // Adjust current index
            let mut current = self.current_index.lock().await;
            if let Some(idx) = *current {
                if index < idx {
                    *current = Some(idx.saturating_sub(1));
                } else if index == idx {
                    *current = None; // Current was removed
                }
            }
        }
        let _ = self.event_tx.send(PlaybackEvent::QueueChanged { queue: queue.iter().cloned().collect() });
        Ok(())
    }

    pub async fn clear_queue(&self) -> Result<()> {
        self.queue.lock().await.clear();
        *self.current_index.lock().await = None;
        let _ = self.event_tx.send(PlaybackEvent::QueueChanged { queue: vec![] });
        Ok(())
    }

    pub async fn get_current_track(&self) -> Result<Option<QueueItem>> {
        let queue = self.queue.lock().await;
        let current = *self.current_index.lock().await;
        Ok(current.and_then(|i| queue.get(i).cloned()))
    }

    pub async fn get_progress(&self) -> Result<PlaybackState> {
        Ok(self.audio.get_playback_state())
    }

    pub async fn restore_session(&self) -> Result<()> {
        // Restore queue, position, etc. from database
        Ok(())
    }

    /// Subscribe to playback events
    pub async fn subscribe(&self) -> Option<mpsc::UnboundedReceiver<PlaybackEvent>> {
        self.event_rx.lock().await.take()
    }
}