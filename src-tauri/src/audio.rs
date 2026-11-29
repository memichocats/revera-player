//! Audio engine using rodio with symphonia for decoding

use std::sync::{Arc, Mutex};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use symphonia::core::{
    codecs::DecoderOptions,
    formats::FormatOptions,
    io::MediaSourceStream,
    meta::MetadataOptions,
    probe::Hint,
};
use crate::Result;
use serde::{Deserialize, Serialize};
use std::io::{BufReader, Cursor};
use std::fs::File;
use std::path::Path;

/// Equalizer band
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EqualizerBand {
    pub frequency: f32,
    pub gain: f32, // -20.0 to +20.0 dB
    pub q: f32,
}

impl Default for EqualizerBand {
    fn default() -> Self {
        Self {
            frequency: 1000.0,
            gain: 0.0,
            q: 1.0,
        }
    }
}

/// Equalizer preset
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EqualizerPreset {
    pub name: String,
    pub bands: Vec<EqualizerBand>,
}

/// Playback state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaybackState {
    pub playing: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub volume: f32,
    pub speed: f32,
    pub repeat_mode: RepeatMode,
    pub shuffle: bool,
}

/// Repeat mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RepeatMode {
    Off,
    All,
    One,
}

impl Default for RepeatMode {
    fn default() -> Self {
        Self::Off
    }
}

/// Audio engine
pub struct AudioEngine {
    stream_handle: OutputStreamHandle,
    sink: Arc<Mutex<Option<Sink>>>,
    current_source: Arc<Mutex<Option<Box<dyn Source<Item = f32> + Send>>>>,
    equalizer: Arc<Mutex<Vec<EqualizerBand>>>,
    volume: Arc<Mutex<f32>>,
    speed: Arc<Mutex<f32>>,
    skip_silence: Arc<Mutex<bool>>,
    playback_state: Arc<Mutex<PlaybackState>>,
    presets: Vec<EqualizerPreset>,
}

impl AudioEngine {
    pub fn new() -> Result<Self> {
        let (_stream, stream_handle) = OutputStream::try_default()?;
        // `OutputStream` is !Send/!Sync in rodio 0.19 (it wraps a cpal::Stream), and
        // AudioEngine must be Send+Sync to live in Tauri's state. Leak the stream
        // instead of storing it: the handle is Send+Sync and keeps audio playing.
        std::mem::forget(_stream);
        
        let presets = vec![
            EqualizerPreset {
                name: "Flat".to_string(),
                bands: vec![
                    EqualizerBand { frequency: 60.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 170.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 310.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 600.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 1000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 3000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 6000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 12000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 14000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 16000.0, gain: 0.0, q: 1.0 },
                ],
            },
            EqualizerPreset {
                name: "Bass Boost".to_string(),
                bands: vec![
                    EqualizerBand { frequency: 60.0, gain: 6.0, q: 1.0 },
                    EqualizerBand { frequency: 170.0, gain: 4.0, q: 1.0 },
                    EqualizerBand { frequency: 310.0, gain: 2.0, q: 1.0 },
                    EqualizerBand { frequency: 600.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 1000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 3000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 6000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 12000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 14000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 16000.0, gain: 0.0, q: 1.0 },
                ],
            },
            EqualizerPreset {
                name: "Treble Boost".to_string(),
                bands: vec![
                    EqualizerBand { frequency: 60.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 170.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 310.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 600.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 1000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 3000.0, gain: 2.0, q: 1.0 },
                    EqualizerBand { frequency: 6000.0, gain: 4.0, q: 1.0 },
                    EqualizerBand { frequency: 12000.0, gain: 6.0, q: 1.0 },
                    EqualizerBand { frequency: 14000.0, gain: 6.0, q: 1.0 },
                    EqualizerBand { frequency: 16000.0, gain: 6.0, q: 1.0 },
                ],
            },
            EqualizerPreset {
                name: "Vocal".to_string(),
                bands: vec![
                    EqualizerBand { frequency: 60.0, gain: -3.0, q: 1.0 },
                    EqualizerBand { frequency: 170.0, gain: -2.0, q: 1.0 },
                    EqualizerBand { frequency: 310.0, gain: 1.0, q: 1.0 },
                    EqualizerBand { frequency: 600.0, gain: 3.0, q: 1.0 },
                    EqualizerBand { frequency: 1000.0, gain: 4.0, q: 1.0 },
                    EqualizerBand { frequency: 3000.0, gain: 3.0, q: 1.0 },
                    EqualizerBand { frequency: 6000.0, gain: 1.0, q: 1.0 },
                    EqualizerBand { frequency: 12000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 14000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 16000.0, gain: 0.0, q: 1.0 },
                ],
            },
            EqualizerPreset {
                name: "Rock".to_string(),
                bands: vec![
                    EqualizerBand { frequency: 60.0, gain: 4.0, q: 1.0 },
                    EqualizerBand { frequency: 170.0, gain: 2.0, q: 1.0 },
                    EqualizerBand { frequency: 310.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 600.0, gain: -2.0, q: 1.0 },
                    EqualizerBand { frequency: 1000.0, gain: -1.0, q: 1.0 },
                    EqualizerBand { frequency: 3000.0, gain: 2.0, q: 1.0 },
                    EqualizerBand { frequency: 6000.0, gain: 4.0, q: 1.0 },
                    EqualizerBand { frequency: 12000.0, gain: 4.0, q: 1.0 },
                    EqualizerBand { frequency: 14000.0, gain: 2.0, q: 1.0 },
                    EqualizerBand { frequency: 16000.0, gain: 0.0, q: 1.0 },
                ],
            },
            EqualizerPreset {
                name: "Electronic".to_string(),
                bands: vec![
                    EqualizerBand { frequency: 60.0, gain: 5.0, q: 1.0 },
                    EqualizerBand { frequency: 170.0, gain: 3.0, q: 1.0 },
                    EqualizerBand { frequency: 310.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 600.0, gain: -2.0, q: 1.0 },
                    EqualizerBand { frequency: 1000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 3000.0, gain: 2.0, q: 1.0 },
                    EqualizerBand { frequency: 6000.0, gain: 4.0, q: 1.0 },
                    EqualizerBand { frequency: 12000.0, gain: 3.0, q: 1.0 },
                    EqualizerBand { frequency: 14000.0, gain: 1.0, q: 1.0 },
                    EqualizerBand { frequency: 16000.0, gain: 0.0, q: 1.0 },
                ],
            },
            EqualizerPreset {
                name: "Classical".to_string(),
                bands: vec![
                    EqualizerBand { frequency: 60.0, gain: 2.0, q: 1.0 },
                    EqualizerBand { frequency: 170.0, gain: 2.0, q: 1.0 },
                    EqualizerBand { frequency: 310.0, gain: 1.0, q: 1.0 },
                    EqualizerBand { frequency: 600.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 1000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 3000.0, gain: 1.0, q: 1.0 },
                    EqualizerBand { frequency: 6000.0, gain: 2.0, q: 1.0 },
                    EqualizerBand { frequency: 12000.0, gain: 3.0, q: 1.0 },
                    EqualizerBand { frequency: 14000.0, gain: 3.0, q: 1.0 },
                    EqualizerBand { frequency: 16000.0, gain: 2.0, q: 1.0 },
                ],
            },
            EqualizerPreset {
                name: "Pop".to_string(),
                bands: vec![
                    EqualizerBand { frequency: 60.0, gain: 2.0, q: 1.0 },
                    EqualizerBand { frequency: 170.0, gain: 3.0, q: 1.0 },
                    EqualizerBand { frequency: 310.0, gain: 2.0, q: 1.0 },
                    EqualizerBand { frequency: 600.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 1000.0, gain: 1.0, q: 1.0 },
                    EqualizerBand { frequency: 3000.0, gain: 3.0, q: 1.0 },
                    EqualizerBand { frequency: 6000.0, gain: 2.0, q: 1.0 },
                    EqualizerBand { frequency: 12000.0, gain: 1.0, q: 1.0 },
                    EqualizerBand { frequency: 14000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 16000.0, gain: 0.0, q: 1.0 },
                ],
            },
            EqualizerPreset {
                name: "Acoustic".to_string(),
                bands: vec![
                    EqualizerBand { frequency: 60.0, gain: 1.0, q: 1.0 },
                    EqualizerBand { frequency: 170.0, gain: 2.0, q: 1.0 },
                    EqualizerBand { frequency: 310.0, gain: 2.0, q: 1.0 },
                    EqualizerBand { frequency: 600.0, gain: 1.0, q: 1.0 },
                    EqualizerBand { frequency: 1000.0, gain: 0.0, q: 1.0 },
                    EqualizerBand { frequency: 3000.0, gain: 1.0, q: 1.0 },
                    EqualizerBand { frequency: 6000.0, gain: 2.0, q: 1.0 },
                    EqualizerBand { frequency: 12000.0, gain: 2.0, q: 1.0 },
                    EqualizerBand { frequency: 14000.0, gain: 1.0, q: 1.0 },
                    EqualizerBand { frequency: 16000.0, gain: 0.0, q: 1.0 },
                ],
            },
        ];

        Ok(Self {
            stream_handle,
            sink: Arc::new(Mutex::new(None)),
            current_source: Arc::new(Mutex::new(None)),
            equalizer: Arc::new(Mutex::new(presets[0].bands.clone())),
            volume: Arc::new(Mutex::new(0.8)),
            speed: Arc::new(Mutex::new(1.0)),
            skip_silence: Arc::new(Mutex::new(false)),
            playback_state: Arc::new(Mutex::new(PlaybackState {
                playing: false,
                position_ms: 0,
                duration_ms: 0,
                volume: 0.8,
                speed: 1.0,
                repeat_mode: RepeatMode::Off,
                shuffle: false,
            })),
            presets,
        })
    }

    /// Play a local audio file
    pub fn play_file(&self, path: &Path) -> Result<()> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let source = Decoder::new(reader)?;
        
        let sink = Sink::try_new(&self.stream_handle)?;
        sink.set_volume(*self.volume.lock().unwrap());
        sink.append(source);
        
        *self.sink.lock().unwrap() = Some(sink);
        self.update_playback_state(|s| {
            s.playing = true;
            s.position_ms = 0;
        });
        
        Ok(())
    }

    /// Play from a URL (HTTP stream)
    pub async fn play_url(&self, url: &str) -> Result<()> {
        let response = reqwest::get(url).await?;
        let bytes = response.bytes().await?;
        let cursor = Cursor::new(bytes);
        let source = Decoder::new(cursor)?;
        
        let sink = Sink::try_new(&self.stream_handle)?;
        sink.set_volume(*self.volume.lock().unwrap());
        sink.append(source);
        
        *self.sink.lock().unwrap() = Some(sink);
        self.update_playback_state(|s| {
            s.playing = true;
            s.position_ms = 0;
        });
        
        Ok(())
    }

    pub fn pause(&self) {
        if let Some(sink) = self.sink.lock().unwrap().as_ref() {
            sink.pause();
            self.update_playback_state(|s| s.playing = false);
        }
    }

    pub fn resume(&self) {
        if let Some(sink) = self.sink.lock().unwrap().as_ref() {
            sink.play();
            self.update_playback_state(|s| s.playing = true);
        }
    }

    pub fn stop(&self) {
        *self.sink.lock().unwrap() = None;
        self.update_playback_state(|s| {
            s.playing = false;
            s.position_ms = 0;
        });
    }

    pub fn seek(&self, position_ms: u64) -> Result<()> {
        // Rodio doesn't support seeking directly on Sink
        // Would need to recreate the source
        // For now, just update the state
        self.update_playback_state(|s| s.position_ms = position_ms);
        Ok(())
    }

    pub fn set_volume(&self, volume: f32) {
        let vol = volume.clamp(0.0, 1.0);
        *self.volume.lock().unwrap() = vol;
        if let Some(sink) = self.sink.lock().unwrap().as_ref() {
            sink.set_volume(vol);
        }
        self.update_playback_state(|s| s.volume = vol);
    }

    pub fn set_playback_speed(&self, speed: f32) {
        let sp = speed.clamp(0.5, 2.0);
        *self.speed.lock().unwrap() = sp;
        self.update_playback_state(|s| s.speed = sp);
        // Note: Actual speed change requires resampling the source
    }

    pub fn set_skip_silence(&self, enabled: bool) {
        *self.skip_silence.lock().unwrap() = enabled;
    }

    pub fn get_equalizer(&self) -> Vec<EqualizerBand> {
        self.equalizer.lock().unwrap().clone()
    }

    pub fn set_equalizer(&self, bands: Vec<EqualizerBand>) -> Result<()> {
        *self.equalizer.lock().unwrap() = bands;
        Ok(())
    }

    pub fn get_presets(&self) -> Vec<EqualizerPreset> {
        self.presets.clone()
    }

    pub fn get_playback_state(&self) -> PlaybackState {
        self.playback_state.lock().unwrap().clone()
    }

    fn update_playback_state<F>(&self, f: F) where F: FnOnce(&mut PlaybackState) {
        let mut state = self.playback_state.lock().unwrap();
        f(&mut state);
    }

    /// Decode audio file with symphonia for metadata
    pub async fn decode_metadata(&self, path: &Path) -> Result<AudioMetadata> {
        let file = File::open(path)?;
        let mss = MediaSourceStream::new(Box::new(file), Default::default());
        
        let hint = Hint::new();
        let format_opts = FormatOptions::default();
        let metadata_opts = MetadataOptions::default();
        let decoder_opts = DecoderOptions::default();
        
        let probed = symphonia::default::get_probe()
            .format(&hint, mss, &format_opts, &metadata_opts)?;
        
        let format = probed.format;
        let track = format.default_track().ok_or_else(|| crate::Error::InvalidState("No default track".to_string()))?;
        let codec_params = track.codec_params.clone();

        let duration = codec_params
            .time_base
            .and_then(|tb| codec_params.n_frames.map(|n| (n as f64 * tb.denom as f64 / tb.numer as f64) as u64))
            .unwrap_or(0);

        Ok(AudioMetadata {
            duration_ms: duration,
            sample_rate: codec_params.sample_rate.unwrap_or(44100),
            // Channels::count() -> usize, but AudioMetadata.channels is u16
            channels: codec_params.channels.map(|c| c.count()).unwrap_or(2) as u16,
            bit_depth: codec_params.bits_per_sample.unwrap_or(16),
            codec: format_short_name(codec_params.codec),
            // CodecParameters has no bit_rate field in symphonia 0.5
            bitrate: None,
        })
    }
}

/// Audio metadata extracted from file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioMetadata {
    pub duration_ms: u64,
    pub sample_rate: u32,
    pub channels: u16,
    pub bit_depth: u32,
    pub codec: String,
    pub bitrate: Option<u64>,
}

fn format_short_name(codec: symphonia::core::codecs::CodecType) -> String {
    match codec {
        symphonia::core::codecs::CODEC_TYPE_MP3 => "MP3".to_string(),
        symphonia::core::codecs::CODEC_TYPE_FLAC => "FLAC".to_string(),
        symphonia::core::codecs::CODEC_TYPE_AAC => "AAC".to_string(),
        symphonia::core::codecs::CODEC_TYPE_OPUS => "Opus".to_string(),
        symphonia::core::codecs::CODEC_TYPE_VORBIS => "Vorbis".to_string(),
        symphonia::core::codecs::CODEC_TYPE_ALAC => "ALAC".to_string(),
        // WAV is a container, not a codec type; and there is no bare CODEC_TYPE_PCM,
        // only the individual signed/unsigned PCM variants.
        c @ symphonia::core::codecs::CODEC_TYPE_PCM_S16LE
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_S16BE
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_U16LE
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_U16BE
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_S24LE
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_S24BE
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_U24LE
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_U24BE
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_S32LE
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_S32BE
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_U32LE
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_U32BE
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_F32LE
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_F32BE
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_F64LE
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_F64BE
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_MULAW
        | c @ symphonia::core::codecs::CODEC_TYPE_PCM_ALAW => "PCM".to_string(),
        _ => format!("{:?}", codec),
    }
}