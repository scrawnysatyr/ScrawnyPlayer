pub mod bottom_bar;
pub mod explorer;
pub mod library;
pub mod lyrics_view;
pub mod theme;

use crate::model::{AppConfig, FolderNode, LyricLine, Lyrics, RightTab, Track, ViewMode};
use crate::player::AudioPlayer;
use crate::scanner;
use base64::Engine as _;
use dioxus::prelude::*;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

thread_local! {
    static AUDIO_PLAYER: RefCell<Option<AudioPlayer>> = const { RefCell::new(None) };
}

pub struct PlayerState {
    pub config: AppConfig,
    pub folder_trees: Vec<FolderNode>,
    pub expanded_folders: HashSet<PathBuf>,
    pub active_folder: Option<PathBuf>,
    pub tracks: Vec<Track>,
    pub right_tab: RightTab,
    pub view_mode: ViewMode,
    pub selected_artist: Option<String>,
    pub selected_album: Option<String>,
    pub manual_queue: Vec<Track>,
    pub current_track: Option<Track>,
    pub current_lyrics: Lyrics,
    pub fullscreen_lyrics: bool,
    pub status_error: Option<String>,
    pub cover_data_uris: HashMap<PathBuf, String>,
    pub position_secs: f32,
    pub is_playing: bool,
    pub ambient_color: u32,
}

impl PlayerState {
    pub fn init() -> Self {
        let config = AppConfig::load();
        AUDIO_PLAYER.with(|cell| {
            *cell.borrow_mut() = AudioPlayer::new(config.volume).ok();
        });

        let mut expanded_folders = HashSet::new();
        for root in &config.root_folders {
            expanded_folders.insert(root.clone());
        }

        let mut state = Self {
            active_folder: config.active_folder.clone(),
            config,
            folder_trees: Vec::new(),
            expanded_folders,
            tracks: Vec::new(),
            right_tab: RightTab::List,
            view_mode: ViewMode::List,
            selected_artist: None,
            selected_album: None,
            manual_queue: Vec::new(),
            current_track: None,
            current_lyrics: Lyrics::default(),
            fullscreen_lyrics: false,
            status_error: None,
            cover_data_uris: HashMap::new(),
            position_secs: 0.0,
            is_playing: false,
            ambient_color: 0x2a140a,
        };

        state.rebuild_folder_trees();
        if let Some(folder) = state.active_folder.clone() {
            if folder.exists() {
                state.load_folder_tracks(&folder);
            } else {
                state.active_folder = None;
            }
        }
        state
    }

    pub fn rebuild_folder_trees(&mut self) {
        self.folder_trees = self
            .config
            .root_folders
            .iter()
            .filter(|p| p.exists())
            .map(|p| scanner::build_folder_tree(p))
            .collect();
    }

    pub fn add_root_folder(&mut self, path: PathBuf) {
        if !self.config.root_folders.contains(&path) {
            self.config.root_folders.push(path.clone());
        }
        self.expanded_folders.insert(path.clone());
        self.rebuild_folder_trees();
        self.select_folder(path);
        self.config.save();
    }

    pub fn remove_root_folder(&mut self, path: &Path) {
        self.config.root_folders.retain(|p| p != path);
        if self
            .active_folder
            .as_ref()
            .map(|a| a.starts_with(path))
            .unwrap_or(false)
        {
            self.active_folder = None;
            self.config.active_folder = None;
            self.tracks.clear();
        }
        self.rebuild_folder_trees();
        self.config.save();
    }

    pub fn select_folder(&mut self, path: PathBuf) {
        self.active_folder = Some(path.clone());
        self.config.active_folder = Some(path.clone());
        self.selected_artist = None;
        self.selected_album = None;
        self.load_folder_tracks(&path);
        self.config.save();
    }

    fn load_folder_tracks(&mut self, path: &Path) {
        self.tracks = scanner::scan_folder_tracks(path);
        for track in &self.tracks {
            if !self.cover_data_uris.contains_key(&track.path)
                && let Some(bytes) = &track.cover_art
                && let Some(uri) = encode_cover_data_uri(bytes)
            {
                self.cover_data_uris.insert(track.path.clone(), uri);
            }
        }
    }

    pub fn play_track(&mut self, track: Track) {
        let res = AUDIO_PLAYER.with(|cell| {
            let mut borrow = cell.borrow_mut();
            let Some(player) = borrow.as_mut() else {
                return Err("Audio device unavailable".to_string());
            };
            player.play(&track.path)
        });

        match res {
            Ok(()) => {
                self.status_error = None;
                self.current_lyrics = scanner::load_lyrics_for_track(&track);
                self.ambient_color = compute_ambient_color(track.cover_art.as_deref());
                if !self.cover_data_uris.contains_key(&track.path)
                    && let Some(bytes) = &track.cover_art
                    && let Some(uri) = encode_cover_data_uri(bytes)
                {
                    self.cover_data_uris.insert(track.path.clone(), uri);
                }
                self.position_secs = 0.0;
                self.is_playing = true;
                self.current_track = Some(track);
            }
            Err(err) => {
                self.status_error = Some(err);
                self.is_playing = false;
            }
        }
    }

    pub fn toggle_pause(&mut self) {
        AUDIO_PLAYER.with(|cell| {
            if let Some(player) = cell.borrow().as_ref() {
                player.toggle_pause();
                self.is_playing = !player.is_paused();
            }
        });
    }

    pub fn seek(&mut self, secs: f32) {
        AUDIO_PLAYER.with(|cell| {
            if let Some(player) = cell.borrow().as_ref() {
                player.seek(secs);
                self.position_secs = secs.max(0.0);
            }
        });
    }

    pub fn set_volume(&mut self, vol: f32) {
        let v = vol.clamp(0.0, 1.0);
        self.config.volume = v;
        AUDIO_PLAYER.with(|cell| {
            if let Some(player) = cell.borrow_mut().as_mut() {
                player.set_volume(v);
            }
        });
        self.config.save();
    }

    pub fn enqueue_manual(&mut self, track: Track) {
        self.manual_queue.push(track);
    }

    pub fn play_next(&mut self) {
        if !self.manual_queue.is_empty() {
            let next = self.manual_queue.remove(0);
            self.play_track(next);
            return;
        }
        if self.tracks.is_empty() {
            return;
        }
        let next_idx = if let Some(cur) = &self.current_track {
            self.tracks
                .iter()
                .position(|t| t.path == cur.path)
                .map(|i| (i + 1) % self.tracks.len())
                .unwrap_or(0)
        } else {
            0
        };
        let next = self.tracks[next_idx].clone();
        self.play_track(next);
    }

    pub fn play_prev(&mut self) {
        if self.tracks.is_empty() {
            return;
        }
        if self.position_secs > 3.0 {
            self.seek(0.0);
            return;
        }
        let prev_idx = if let Some(cur) = &self.current_track {
            self.tracks
                .iter()
                .position(|t| t.path == cur.path)
                .map(|i| if i == 0 { self.tracks.len() - 1 } else { i - 1 })
                .unwrap_or(0)
        } else {
            0
        };
        let prev = self.tracks[prev_idx].clone();
        self.play_track(prev);
    }
}

#[component]
pub fn App() -> Element {
    let mut state = use_signal(PlayerState::init);

    use_future(move || async move {
        loop {
            tokio::time::sleep(Duration::from_millis(80)).await;
            let (finished, pos, playing) = AUDIO_PLAYER.with(|cell| {
                let borrow = cell.borrow();
                if let Some(p) = borrow.as_ref() {
                    (p.is_finished(), p.position_secs(), !p.is_paused())
                } else {
                    (false, 0.0, false)
                }
            });
            let mut s = state.write();
            if s.current_track.is_some() && finished {
                s.play_next();
            } else {
                s.position_secs = pos;
                s.is_playing = s.current_track.is_some() && playing;
            }
        }
    });

    let show_lyrics = state.read().fullscreen_lyrics;

    rsx! {
        style { "{theme::APP_CSS}" }
        div { class: "app-root",
            div { class: "bg-grid" }
            div { class: "bg-glow" }
            if show_lyrics {
                lyrics_view::LyricsView { state }
            } else {
                div { class: "workspace",
                    explorer::FolderExplorer { state }
                    library::LibraryView { state }
                }
            }
            bottom_bar::BottomBar { state }
        }
    }
}

pub fn format_time(secs: f32) -> String {
    let total = secs.max(0.0).round() as u32;
    let mins = total / 60;
    let rem = total % 60;
    format!("{mins:02}:{rem:02}")
}

pub fn find_active_line(lines: &[LyricLine], pos: f32) -> Option<usize> {
    lines
        .iter()
        .rposition(|line| pos >= line.start_secs)
}

fn encode_cover_data_uri(bytes: &[u8]) -> Option<String> {
    let mime = if bytes.starts_with(b"\x89PNG") {
        "image/png"
    } else if bytes.starts_with(b"RIFF") {
        "image/webp"
    } else {
        "image/jpeg"
    };
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    Some(format!("data:{mime};base64,{b64}"))
}

fn compute_ambient_color(cover: Option<&[u8]>) -> u32 {
    let Some(bytes) = cover else {
        return 0x2a140a;
    };
    let Ok(img) = image::load_from_memory(bytes) else {
        return 0x2a140a;
    };
    let thumb = img.thumbnail(8, 8).to_rgb8();
    let (mut r, mut g, mut b, mut n) = (0u64, 0u64, 0u64, 0u64);
    for px in thumb.pixels() {
        r += px[0] as u64;
        g += px[1] as u64;
        b += px[2] as u64;
        n += 1;
    }
    if n == 0 {
        return 0x2a140a;
    }
    let r = ((r / n) / 3).min(90) as u32;
    let g = ((g / n) / 3).min(90) as u32;
    let b = ((b / n) / 3).min(90) as u32;
    (r << 16) | (g << 8) | b
}
