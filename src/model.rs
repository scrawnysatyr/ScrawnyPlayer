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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppConfig {
    pub root_folders: Vec<PathBuf>,
    pub active_folder: Option<PathBuf>,
    pub volume: f32,
    #[serde(default)]
    pub hidden_folders: Vec<PathBuf>,
    #[serde(default)]
    pub bg_mode: BackgroundMode,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            root_folders: Vec::new(),
            active_folder: None,
            volume: 0.8,
            hidden_folders: Vec::new(),
            bg_mode: BackgroundMode::SignatureGrid,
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
