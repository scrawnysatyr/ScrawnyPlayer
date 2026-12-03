use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Track {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_secs: f32,
    pub cover_art: Option<Vec<u8>>,
    pub embedded_lyrics: Option<String>,
}

#[derive(Clone, Debug)]
pub struct FolderNode {
    pub name: String,
    pub path: PathBuf,
    pub children: Vec<FolderNode>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LyricWord {
    pub start_secs: f32,
    pub end_secs: f32,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LyricLine {
    pub start_secs: f32,
    pub end_secs: f32,
    pub text: String,
    pub words: Vec<LyricWord>,
}

#[derive(Clone, Debug, Default)]
pub struct Lyrics {
    pub lines: Vec<LyricLine>,
    pub is_synced: bool,
    pub has_word_sync: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RightTab {
    List,
    Artist,
    Album,
    Queue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    List,
    Cards,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BackgroundMode {
    #[default]
    SignatureGrid,
    OilPaintDrip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LyricsAnim {
    Static,
    #[default]
    Sweep,
    Falling,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LyricsScrollMode {
    #[default]
    Center,
    Free,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum StableTsModel {
    Tiny,
    Base,
    Small,
    Medium,
    #[default]
    LargeV3Turbo,
}

impl StableTsModel {
    pub fn as_str(self) -> &'static str {
        match self {
            StableTsModel::Tiny => "tiny",
            StableTsModel::Base => "base",
            StableTsModel::Small => "small",
            StableTsModel::Medium => "medium",
            StableTsModel::LargeV3Turbo => "large-v3-turbo",
        }
    }
}

fn default_scale() -> f32 {
    1.0
}

fn default_non_hl_scale() -> f32 {
    0.72
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppConfig {
    pub root_folders: Vec<PathBuf>,
    pub active_folder: Option<PathBuf>,
    pub volume: f32,
    #[serde(default)]
    pub hidden_folders: Vec<PathBuf>,
    #[serde(default)]
    pub bg_mode: BackgroundMode,
    #[serde(default)]
    pub lyrics_anim: LyricsAnim,
    #[serde(default)]
    pub lyrics_scroll_mode: LyricsScrollMode,
    #[serde(default = "default_scale")]
    pub lyrics_scale: f32,
    #[serde(default = "default_scale")]
    pub lyrics_hl_scale: f32,
    #[serde(default = "default_non_hl_scale")]
    pub lyrics_non_hl_scale: f32,
    #[serde(default)]
    pub lyrics_offset_secs: f32,
    #[serde(default)]
    pub stable_ts_enabled: bool,
    #[serde(default)]
    pub stable_ts_model: StableTsModel,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            root_folders: Vec::new(),
            active_folder: None,
            volume: 0.8,
            hidden_folders: Vec::new(),
            bg_mode: BackgroundMode::SignatureGrid,
            lyrics_anim: LyricsAnim::Sweep,
            lyrics_scroll_mode: LyricsScrollMode::Center,
            lyrics_scale: 1.0,
            lyrics_hl_scale: 1.0,
            lyrics_non_hl_scale: 0.72,
            lyrics_offset_secs: 0.0,
            stable_ts_enabled: false,
            stable_ts_model: StableTsModel::LargeV3Turbo,
        }
    }
}

impl AppConfig {
    pub fn load() -> Self {
        if let Some(proj) = directories::ProjectDirs::from("com", "scrawny", "ScrawnyPlayer") {
            let path = proj.config_dir().join("config.json");
            if let Ok(data) = std::fs::read_to_string(&path)
                && let Ok(cfg) = serde_json::from_str::<AppConfig>(&data)
            {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        if let Some(proj) = directories::ProjectDirs::from("com", "scrawny", "ScrawnyPlayer") {
            let dir = proj.config_dir();
            if std::fs::create_dir_all(dir).is_ok()
                && let Ok(json) = serde_json::to_string_pretty(self)
            {
                let _ = std::fs::write(dir.join("config.json"), json);
            }
        }
    }
}
