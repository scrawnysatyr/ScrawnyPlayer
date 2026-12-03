pub mod bottom_bar;
pub mod explorer;
pub mod library;
pub mod lrc_panel;
pub mod lyrics_view;
pub mod settings;
pub mod theme;

use crate::model::{
    AppConfig, BackgroundMode, FolderNode, Lyrics, LyricsAnim, LyricsScrollMode, RightTab, Track,
    ViewMode,
};
use crate::player::AudioPlayer;
use crate::scanner;
use gpui::*;
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{Icon, Sizable as _};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub struct ScrawnyPlayerView {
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
    pub player: Option<AudioPlayer>,
    pub status_error: Option<String>,
    pub cover_images: HashMap<PathBuf, Arc<RenderImage>>,
    pub lyrics_scroll_y: f32,
    pub lyrics_line_anim: Vec<f32>,
    pub lyrics_slide_anim: f32,
    pub ambient_color: u32,
    pub cover_palette: Vec<u32>,
    pub drip_time: f32,
    pub context_menu_folder: Option<(PathBuf, bool, Point<Pixels>)>,
    pub seek_bar_bounds: Arc<std::sync::Mutex<Option<Bounds<Pixels>>>>,
    pub volume_bar_bounds: Arc<std::sync::Mutex<Option<Bounds<Pixels>>>>,
    pub lyrics_viewport_bounds: Arc<std::sync::Mutex<Option<Bounds<Pixels>>>>,
    pub active_lyric_bounds: Arc<std::sync::Mutex<Option<Bounds<Pixels>>>>,
    pub content_area_height: Arc<std::sync::Mutex<f32>>,
    pub dragging_seek: bool,
    pub dragging_volume: bool,
    pub play_pause_spin: f32,
    pub play_pause_spin_target: f32,
    pub settings_open: bool,
    pub falling_out_lines: HashMap<usize, Instant>,
    pub fallen_lines: HashSet<usize>,
    pub last_active_lyric_idx: Option<usize>,
    pub stable_ts_running: bool,
    pub stable_ts_status: Option<String>,
    pub stable_ts_log: Vec<String>,
    pub lrc_panel_open: bool,
    pub active_lrc_source: Option<String>,
    pub user_selected_lrc: bool,
    pub online_sources: Vec<crate::online_lyrics::OnlineLyricCandidate>,
    pub online_searching: bool,
    pub last_online_search_path: Option<PathBuf>,
    pub last_auto_synced_path: Option<PathBuf>,
    pub _ticker: Task<()>,
}

impl ScrawnyPlayerView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let config = AppConfig::load();
        let player = AudioPlayer::new(config.volume).ok();
        let mut expanded_folders = HashSet::new();
        for root in &config.root_folders {
            expanded_folders.insert(root.clone());
        }

        let ticker = cx.spawn(async |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                let ok = this.update(cx, |view, cx| {
                    view.tick(cx);
                });
                if ok.is_err() {
                    break;
                }
            }
        });

        let mut view = Self {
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
            player,
            status_error: None,
            cover_images: HashMap::new(),
            lyrics_scroll_y: 0.0,
            lyrics_line_anim: Vec::new(),
            lyrics_slide_anim: 0.0,
            ambient_color: 0x2a140a,
            cover_palette: default_palette(),
            drip_time: 0.0,
            context_menu_folder: None,
            seek_bar_bounds: Arc::new(std::sync::Mutex::new(None)),
            volume_bar_bounds: Arc::new(std::sync::Mutex::new(None)),
            lyrics_viewport_bounds: Arc::new(std::sync::Mutex::new(None)),
            active_lyric_bounds: Arc::new(std::sync::Mutex::new(None)),
            content_area_height: Arc::new(std::sync::Mutex::new(600.0)),
            dragging_seek: false,
            dragging_volume: false,
            play_pause_spin: 0.0,
            play_pause_spin_target: 0.0,
            settings_open: false,
            falling_out_lines: HashMap::new(),
            fallen_lines: HashSet::new(),
            last_active_lyric_idx: None,
            stable_ts_running: false,
            stable_ts_status: None,
            stable_ts_log: Vec::new(),
            lrc_panel_open: false,
            active_lrc_source: None,
            user_selected_lrc: false,
            online_sources: Vec::new(),
            online_searching: false,
            last_online_search_path: None,
            last_auto_synced_path: None,
            _ticker: ticker,
        };

        view.rebuild_folder_trees();
        if let Some(folder) = view.active_folder.clone() {
            if folder.exists() {
                view.load_folder_tracks(&folder);
            } else {
                view.active_folder = None;
            }
        }
        view
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        if !self.online_searching
            && let Some(track) = self.current_track.clone()
            && self.last_online_search_path.as_ref() != Some(&track.path)
        {
            self.last_online_search_path = Some(track.path.clone());
            self.online_searching = true;
            self.online_sources.clear();
            let title = track.title.clone();
            let artist = track.artist.clone();
            let dur = track.duration_secs;
            let track_path = track.path.clone();
            let bg = cx.background_executor().clone();
            cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                let results = bg
                    .spawn(async move {
                        crate::online_lyrics::search_online_lyrics(&title, &artist, dur)
                    })
                    .await;
                let _ = this.update(cx, |view, cx| {
                    if view
                        .current_track
                        .as_ref()
                        .is_some_and(|cur| cur.path == track_path)
                    {
                        view.online_searching = false;
                        view.online_sources = results;
                        let has_local_lrc = track_path.with_extension("lrc").exists();
                        if !view.user_selected_lrc
                            && !has_local_lrc
                            && let Some(best) = view.online_sources.first().cloned()
                        {
                            view.current_lyrics = best.lyrics;
                            view.lyrics_line_anim = vec![0.0; view.current_lyrics.lines.len()];
                            view.falling_out_lines.clear();
                            view.fallen_lines.clear();
                            view.last_active_lyric_idx = None;
                            view.active_lrc_source = Some(best.id);
                        }
                        cx.notify();
                    }
                });
            })
            .detach();
        }

        if self.config.stable_ts_enabled
            && !self.online_searching
            && !self.stable_ts_running
            && !self.current_lyrics.lines.is_empty()
            && !self.current_lyrics.has_word_sync
            && let Some(track) = &self.current_track
            && self.last_auto_synced_path.as_ref() != Some(&track.path)
        {
            self.last_auto_synced_path = Some(track.path.clone());
            self.trigger_stable_ts_for_current(cx);
        }

        let finished = self
            .current_track
            .is_some()
            && self.player.as_ref().map(|p| p.is_finished()).unwrap_or(false);
        if finished {
            self.play_next();
            cx.notify();
            return;
        }

        let dt = 0.016_f32;
        let spin_diff = (self.play_pause_spin_target - self.play_pause_spin).abs();
        if spin_diff > 0.002 {
            self.play_pause_spin +=
                (self.play_pause_spin_target - self.play_pause_spin) * (1.0 - (-16.0 * dt).exp());
        } else {
            self.play_pause_spin = self.play_pause_spin_target;
        }

        let slide_target = if self.fullscreen_lyrics { 1.0 } else { 0.0 };
        let slide_diff = (slide_target - self.lyrics_slide_anim).abs();
        if slide_diff > 0.002 {
            self.lyrics_slide_anim += (slide_target - self.lyrics_slide_anim) * (1.0 - (-14.0 * dt).exp());
        } else {
            self.lyrics_slide_anim = slide_target;
        }

        let mut center_err_active = false;
        if (self.fullscreen_lyrics || self.lyrics_slide_anim > 0.01)
            && self.current_lyrics.is_synced
            && !self.current_lyrics.lines.is_empty()
        {
            let pos = (self.position_secs() + self.config.lyrics_offset_secs).max(0.0);
            let active_idx = find_active_line(&self.current_lyrics.lines, pos);
            if self.lyrics_line_anim.len() != self.current_lyrics.lines.len() {
                self.lyrics_line_anim = vec![0.0; self.current_lyrics.lines.len()];
            }
            if self.config.lyrics_scroll_mode == LyricsScrollMode::Center
                && let (Some(vp), Some(act)) = (
                    *self.lyrics_viewport_bounds.lock().unwrap(),
                    *self.active_lyric_bounds.lock().unwrap(),
                )
            {
                let viewport_center_y = f32::from(vp.top()) + f32::from(vp.size.height) * 0.5;
                let active_center_y = f32::from(act.top()) + f32::from(act.size.height) * 0.5;
                let err = active_center_y - viewport_center_y;
                if err.abs() > 0.5 {
                    let alpha = 1.0 - (-10.0 * dt).exp();
                    self.lyrics_scroll_y = (self.lyrics_scroll_y + err * alpha).max(0.0);
                    center_err_active = true;
                }
            }
            for (idx, anim) in self.lyrics_line_anim.iter_mut().enumerate() {
                let target = if active_idx == Some(idx) { 1.0 } else { 0.0 };
                *anim += (target - *anim) * (1.0 - (-10.0 * dt).exp());
            }

            if self.config.lyrics_anim == LyricsAnim::Falling {
                if active_idx != self.last_active_lyric_idx {
                    if let Some(prev) = self.last_active_lyric_idx
                        && !self.falling_out_lines.contains_key(&prev)
                        && !self.fallen_lines.contains(&prev)
                    {
                        self.falling_out_lines.insert(prev, Instant::now());
                    }
                    if let Some(cur) = active_idx {
                        self.falling_out_lines.remove(&cur);
                        self.fallen_lines.remove(&cur);
                    }
                    self.last_active_lyric_idx = active_idx;
                }
                if let Some(cur) = active_idx
                    && let Some(line) = self.current_lyrics.lines.get(cur)
                    && let Some(last_w) = line.words.last()
                    && pos >= last_w.end_secs
                    && !self.falling_out_lines.contains_key(&cur)
                    && !self.fallen_lines.contains(&cur)
                {
                    self.falling_out_lines.insert(cur, Instant::now());
                }
                let expired: Vec<usize> = self
                    .falling_out_lines
                    .iter()
                    .filter(|(_, start)| start.elapsed().as_secs_f32() >= 0.85)
                    .map(|(&idx, _)| idx)
                    .collect();
                for idx in expired {
                    self.falling_out_lines.remove(&idx);
                    self.fallen_lines.insert(idx);
                }
            }
        }

        if self.config.bg_mode == BackgroundMode::OilPaintDrip {
            self.drip_time += 0.016;
        }

        if self.is_playing()
            || self.fullscreen_lyrics
            || slide_diff > 0.002
            || spin_diff > 0.002
            || center_err_active
            || !self.falling_out_lines.is_empty()
            || self.config.bg_mode == BackgroundMode::OilPaintDrip
        {
            cx.notify();
        }
    }

    pub fn rebuild_folder_trees(&mut self) {
        let hidden = &self.config.hidden_folders;
        self.folder_trees = self
            .config
            .root_folders
            .iter()
            .filter(|p| p.exists() && !hidden.iter().any(|h| h == *p))
            .map(|p| {
                scanner::build_folder_tree(p, hidden).unwrap_or_else(|| FolderNode {
                    name: p
                        .file_name()
                        .and_then(|n| n.to_str())
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| p.display().to_string()),
                    path: p.clone(),
                    children: Vec::new(),
                })
            })
            .collect();
    }

    pub fn add_root_folder(&mut self, path: PathBuf) {
        self.config.hidden_folders.retain(|p| p != &path);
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

    pub fn hide_folder(&mut self, path: &Path) {
        if !self.config.hidden_folders.iter().any(|p| p == path) {
            self.config.hidden_folders.push(path.to_path_buf());
        }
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
            if !self.cover_images.contains_key(&track.path)
                && let Some(bytes) = &track.cover_art
                && let Some(img) = decode_cover_image(bytes)
            {
                self.cover_images.insert(track.path.clone(), img);
            }
        }
    }

    pub fn play_track(&mut self, track: Track) {
        let Some(player) = self.player.as_mut() else {
            self.status_error = Some("Audio device unavailable".to_string());
            return;
        };

        match player.play(&track.path) {
            Ok(()) => {
                self.status_error = None;
                self.current_lyrics = scanner::load_lyrics_for_track(&track);
                self.current_lyrics.lines.retain(|l| {
                    !l.text.trim().is_empty() || l.words.iter().any(|w| !w.text.trim().is_empty())
                });
                self.lyrics_scroll_y = 0.0;
                self.lyrics_line_anim = vec![0.0; self.current_lyrics.lines.len()];
                self.falling_out_lines.clear();
                self.fallen_lines.clear();
                self.last_active_lyric_idx = None;
                self.active_lrc_source = None;
                self.user_selected_lrc = false;
                self.online_sources.clear();
                self.online_searching = false;
                self.last_online_search_path = None;
                self.play_pause_spin_target += 1.0;
                self.ambient_color = compute_ambient_color(track.cover_art.as_deref());
                self.cover_palette = extract_cover_palette(track.cover_art.as_deref());
                if !self.cover_images.contains_key(&track.path)
                    && let Some(bytes) = &track.cover_art
                    && let Some(img) = decode_cover_image(bytes)
                {
                    self.cover_images.insert(track.path.clone(), img);
                }
                self.current_track = Some(track);
            }
            Err(err) => {
                self.status_error = Some(err);
            }
        }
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
        if let Some(player) = &self.player
            && player.position_secs() > 3.0
        {
            player.seek(0.0);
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

    pub fn position_secs(&self) -> f32 {
        self.player.as_ref().map(|p| p.position_secs()).unwrap_or(0.0)
    }

    pub fn is_playing(&self) -> bool {
        self.current_track.is_some()
            && self
                .player
                .as_ref()
                .map(|p| !p.is_paused() && !p.is_finished())
                .unwrap_or(false)
    }

    pub fn is_paused(&self) -> bool {
        self.player.as_ref().map(|p| p.is_paused()).unwrap_or(true)
    }

    pub fn volume(&self) -> f32 {
        self.player
            .as_ref()
            .map(|p| p.volume())
            .unwrap_or(self.config.volume)
    }

    pub fn set_volume(&mut self, v: f32) {
        let clamped = v.clamp(0.0, 1.0);
        self.config.volume = clamped;
        if let Some(player) = &mut self.player {
            player.set_volume(clamped);
        }
        self.config.save();
    }

    pub fn trigger_stable_ts_for_current(&mut self, cx: &mut Context<Self>) {
        if self.stable_ts_running {
            return;
        }
        let Some(track) = self.current_track.clone() else {
            return;
        };
        let model_name = self.config.stable_ts_model.as_str().to_string();
        let plain_lyrics = if self.current_lyrics.lines.is_empty() {
            None
        } else {
            let joined = self
                .current_lyrics
                .lines
                .iter()
                .map(|l| l.text.trim())
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("\n");
            if joined.is_empty() {
                None
            } else {
                Some(joined)
            }
        };

        self.stable_ts_running = true;
        let start_msg = format!("Started stable-ts ({model_name}) for {}", track.title);
        self.stable_ts_status = Some(format!("Downloading/running ({model_name})..."));
        self.stable_ts_log.push(start_msg);
        cx.notify();

        let track_path = track.path.clone();
        let bg = cx.background_executor().clone();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let res = bg
                .spawn(async move {
                    crate::stable_ts::generate_enhanced_lrc(
                        &track_path,
                        plain_lyrics.as_deref(),
                        &model_name,
                    )
                })
                .await;

            let _ = this.update(cx, |view, cx| {
                view.stable_ts_running = false;
                match res {
                    Ok(out_path) => {
                        if view
                            .current_track
                            .as_ref()
                            .is_some_and(|cur| cur.path == track.path)
                        {
                            view.current_lyrics = scanner::load_lyrics_for_track(&track);
                            view.current_lyrics.lines.retain(|l| {
                                !l.text.trim().is_empty()
                                    || l.words.iter().any(|w| !w.text.trim().is_empty())
                            });
                            view.lyrics_line_anim = vec![0.0; view.current_lyrics.lines.len()];
                            view.falling_out_lines.clear();
                            view.fallen_lines.clear();
                            view.last_active_lyric_idx = None;
                        }
                        let out_name = out_path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("lyrics.lrc")
                            .to_string();
                        view.active_lrc_source = Some(out_path.to_string_lossy().to_string());
                        let msg = format!(
                            "Saved {out_name} ({} lines)",
                            view.current_lyrics.lines.len()
                        );
                        view.stable_ts_status = Some(msg.clone());
                        view.stable_ts_log.push(msg);
                    }
                    Err(e) => {
                        let msg = format!("Error: {e}");
                        view.stable_ts_status = Some(msg.clone());
                        view.stable_ts_log.push(msg);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn load_lrc_file(&mut self, path: &Path) {
        if let Ok(content) = std::fs::read_to_string(path) {
            let mut parsed = crate::lyrics::parse_lrc(&content);
            parsed.lines.retain(|l| {
                !l.text.trim().is_empty() || l.words.iter().any(|w| !w.text.trim().is_empty())
            });
            self.current_lyrics = parsed;
            self.lyrics_line_anim = vec![0.0; self.current_lyrics.lines.len()];
            self.falling_out_lines.clear();
            self.fallen_lines.clear();
            self.last_active_lyric_idx = None;
            self.user_selected_lrc = true;
            self.active_lrc_source = Some(path.to_string_lossy().to_string());
        }
    }

    pub fn load_embedded_lyrics(&mut self) {
        if let Some(track) = &self.current_track
            && let Some(raw) = &track.embedded_lyrics
        {
            let mut parsed = crate::lyrics::parse_lrc(raw);
            parsed.lines.retain(|l| {
                !l.text.trim().is_empty() || l.words.iter().any(|w| !w.text.trim().is_empty())
            });
            self.current_lyrics = parsed;
            self.lyrics_line_anim = vec![0.0; self.current_lyrics.lines.len()];
            self.falling_out_lines.clear();
            self.fallen_lines.clear();
            self.last_active_lyric_idx = None;
            self.user_selected_lrc = true;
            self.active_lrc_source = Some("embedded".to_string());
        }
    }

    pub fn select_online_source(&mut self, id: &str) {
        if let Some(found) = self.online_sources.iter().find(|c| c.id == id).cloned() {
            self.current_lyrics = found.lyrics;
            self.lyrics_line_anim = vec![0.0; self.current_lyrics.lines.len()];
            self.falling_out_lines.clear();
            self.fallen_lines.clear();
            self.last_active_lyric_idx = None;
            self.user_selected_lrc = true;
            self.active_lrc_source = Some(found.id);
        }
    }
}

impl Render for ScrawnyPlayerView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut root = div()
            .id("scrawny-player-root")
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(theme::BG_BLACK))
            .text_color(rgb(theme::TEXT_PRIMARY))
            .on_mouse_down(MouseButton::Left, cx.listener(|view, _ev, _window, cx| {
                if view.context_menu_folder.is_some() {
                    view.context_menu_folder = None;
                    cx.notify();
                }
            }))
            .on_mouse_move(cx.listener(|view, ev: &MouseMoveEvent, _window, cx| {
                if view.dragging_seek
                    && let Some(b) = *view.seek_bar_bounds.lock().unwrap()
                {
                    let w = f32::from(b.size.width).max(1.0);
                    let rel = ((f32::from(ev.position.x) - f32::from(b.left())) / w).clamp(0.0, 1.0);
                    if let Some(player) = &view.player {
                        let total = view
                            .current_track
                            .as_ref()
                            .map(|t| t.duration_secs)
                            .unwrap_or(0.0);
                        if total > 0.0 {
                            player.seek(rel * total);
                        }
                    }
                    cx.notify();
                } else if view.dragging_volume {
                    let bounds = *view.volume_bar_bounds.lock().unwrap();
                    if let Some(b) = bounds {
                        let w = f32::from(b.size.width).max(1.0);
                        let rel = ((f32::from(ev.position.x) - f32::from(b.left())) / w).clamp(0.0, 1.0);
                        view.set_volume(rel);
                        cx.notify();
                    }
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|view, _ev, _window, cx| {
                if view.dragging_seek || view.dragging_volume {
                    view.dragging_seek = false;
                    view.dragging_volume = false;
                    cx.notify();
                }
            }))
            .child(scrawny_background(
                self.config.bg_mode,
                &self.cover_palette,
                self.drip_time,
            ))
            .child(render_transparent_titlebar(
                "ScrawnyPlayer",
                self.config.bg_mode,
                cx,
            ))
            .child({
                let content_h_store = self.content_area_height.clone();
                let content_h = *self.content_area_height.lock().unwrap();
                let slide = self.lyrics_slide_anim.clamp(0.0, 1.0);
                let show_lyrics = self.fullscreen_lyrics || slide > 0.002;
                let mut mid = div()
                    .relative()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(
                        canvas(
                            |_bounds, _window, _cx| (),
                            move |bounds, _, _window, _cx| {
                                if let Ok(mut g) = content_h_store.lock() {
                                    *g = f32::from(bounds.size.height).max(1.0);
                                }
                            },
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .size_full()
                            .child(explorer::render(self, cx))
                            .child(library::render(self, cx)),
                    );

                if show_lyrics {
                    mid = mid.child(
                        div()
                            .id("lyrics-overlay-panel")
                            .absolute()
                            .left_0()
                            .right_0()
                            .top(px((1.0 - slide) * content_h))
                            .h(px(content_h))
                            .occlude()
                            .bg(rgb(theme::BG_BLACK))
                            .flex()
                            .flex_col()
                            .overflow_hidden()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .child(scrawny_background(
                                self.config.bg_mode,
                                &self.cover_palette,
                                self.drip_time,
                            ))
                            .child(lyrics_view::render(self, cx)),
                    );
                }
                mid
            })
            .child(bottom_bar::render(self, cx));

        if self.settings_open {
            root = root.child(settings::render(self, cx));
        }

        if self.lrc_panel_open {
            root = root.child(lrc_panel::render(self, cx));
        }

        if let Some((ctx_path, is_root, pos)) = self.context_menu_folder.clone() {
            root = root.child(
                div()
                    .id("folder-context-menu")
                    .absolute()
                    .left(pos.x)
                    .top(pos.y)
                    .w(px(168.0))
                    .p(px(4.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme::SURFACE_DARK))
                    .border_1()
                    .border_color(rgb(theme::BORDER_DARK))
                    .shadow_lg()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .child(
                        div()
                            .id("ctx-remove-folder")
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .px(px(10.0))
                            .py(px(6.0))
                            .rounded(px(4.0))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(theme::HOVER_DARK)))
                            .text_xs()
                            .text_color(rgb(theme::TEXT_PRIMARY))
                            .child(
                                svg()
                                    .path("icons/x-lg.svg")
                                    .size(px(11.0))
                                    .text_color(rgb(theme::ACCENT_ORANGE)),
                            )
                            .child("Remove from list")
                            .on_click(cx.listener(move |view, _ev, _window, cx| {
                                cx.stop_propagation();
                                if is_root {
                                    view.remove_root_folder(&ctx_path);
                                } else {
                                    view.hide_folder(&ctx_path);
                                }
                                view.context_menu_folder = None;
                                cx.notify();
                            })),
                    ),
            );
        }

        root.into_any_element()
    }
}

fn scrawny_background(
    mode: BackgroundMode,
    palette: &[u32],
    drip_time: f32,
) -> impl IntoElement {
    let pal = palette.to_vec();
    canvas(
        |_bounds, _window, _cx| (),
        move |bounds, _, window, _cx| match mode {
            BackgroundMode::SignatureGrid => {
                let grid_step = px(40.0);
                let mut x = bounds.left();
                while x <= bounds.right() {
                    let mut builder = PathBuilder::stroke(px(1.0));
                    builder.move_to(point(x, bounds.top()));
                    builder.line_to(point(x, bounds.bottom()));
                    if let Ok(path) = builder.build() {
                        window.paint_path(path, rgba(0xffffff0a));
                    }
                    x += grid_step;
                }
                let mut y = bounds.top();
                while y <= bounds.bottom() {
                    let mut builder = PathBuilder::stroke(px(1.0));
                    builder.move_to(point(bounds.left(), y));
                    builder.line_to(point(bounds.right(), y));
                    if let Ok(path) = builder.build() {
                        window.paint_path(path, rgba(0xffffff0a));
                    }
                    y += grid_step;
                }
                // Smooth 24-layer concentric radial-style top orange glow (no boxy edges)
                let w = f32::from(bounds.size.width).max(1.0);
                let cx = f32::from(bounds.left()) + w * 0.5;
                let cy = f32::from(bounds.top()) - 40.0;
                let max_rx = w * 0.62;
                let max_ry = 260.0_f32;
                let layers = 24usize;
                for i in 0..layers {
                    let frac = (layers - i) as f32 / layers as f32;
                    let rx = max_rx * frac;
                    let ry = max_ry * frac;
                    window.paint_quad(PaintQuad {
                        bounds: Bounds::new(
                            point(px(cx - rx), px(cy - ry * 0.35)),
                            size(px(rx * 2.0), px(ry * 1.35)),
                        ),
                        corner_radii: Corners::all(px(999.0)),
                        background: rgba(0xff730003).into(),
                        border_widths: Edges::default(),
                        border_color: rgba(0x00000000).into(),
                        border_style: BorderStyle::Solid,
                    });
                }
            }
            BackgroundMode::OilPaintDrip => {
                let w = f32::from(bounds.size.width).max(1.0);
                let h = f32::from(bounds.size.height).max(1.0);
                let cols = 16usize;
                let col_w = w / cols as f32;
                let base_color = pal.first().copied().unwrap_or(0xff7300);
                window.paint_quad(fill(
                    Bounds::new(bounds.origin, size(bounds.size.width, px(h * 0.35))),
                    rgba((base_color << 8) | 0x26),
                ));

                for i in 0..cols {
                    let c1 = pal[i % pal.len()];
                    let c2 = pal[(i + 2) % pal.len()];
                    let phase = i as f32 * 0.75;
                    let wave = (drip_time * 0.9 + phase).sin() * 0.5 + 0.5;
                    let wave2 = (drip_time * 0.55 + phase * 1.4).cos() * 0.5 + 0.5;
                    let drip_h = h * (0.24 + 0.42 * wave + 0.14 * wave2);
                    let x = f32::from(bounds.left()) + i as f32 * col_w - col_w * 0.12;
                    let ribbon_w = col_w * 1.24;

                    // Main oil pigment stream
                    window.paint_quad(fill(
                        Bounds::new(
                            point(px(x), bounds.top()),
                            size(px(ribbon_w), px(drip_h)),
                        ),
                        rgba((c1 << 8) | 0x42),
                    ));
                    // Blended secondary oil streak + heavier drip tip
                    let inner_h = drip_h * (0.72 + 0.2 * wave2);
                    window.paint_quad(fill(
                        Bounds::new(
                            point(px(x + ribbon_w * 0.2), bounds.top()),
                            size(px(ribbon_w * 0.6), px(inner_h)),
                        ),
                        rgba((c2 << 8) | 0x52),
                    ));
                    let tip_r = ribbon_w * 0.42;
                    window.paint_quad(fill(
                        Bounds::new(
                            point(px(x + ribbon_w * 0.29), px(f32::from(bounds.top()) + drip_h - tip_r * 0.5)),
                            size(px(tip_r), px(tip_r)),
                        ),
                        rgba((c1 << 8) | 0x5a),
                    ));
                }
            }
        },
    )
    .absolute()
    .inset_0()
}

fn render_transparent_titlebar(
    title: &str,
    bg_mode: BackgroundMode,
    cx: &mut Context<ScrawnyPlayerView>,
) -> impl IntoElement {
    let is_drip = bg_mode == BackgroundMode::OilPaintDrip;
    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(36.0))
        .pl_4()
        .pr_0()
        .child(
            div()
                .id("titlebar-drag")
                .flex()
                .items_center()
                .gap_2()
                .flex_1()
                .h_full()
                .window_control_area(WindowControlArea::Drag)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .font_weight(FontWeight::BLACK)
                        .text_sm()
                        .child(div().text_color(rgb(theme::ACCENT_ORANGE)).child("S"))
                        .child(div().text_color(rgb(theme::TEXT_PRIMARY)).child(".")),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(theme::TEXT_SECONDARY))
                        .child(title.to_string()),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .h_full()
                .gap(px(4.0))
                .child(
                    Button::new("bg-mode-toggle")
                        .ghost()
                        .small()
                        .icon(Icon::empty().path("icons/grid-fill.svg"))
                        .label(if is_drip { "Oil Drip" } else { "Grid" })
                        .on_click(cx.listener(|view, _ev, _window, cx| {
                            view.config.bg_mode = match view.config.bg_mode {
                                BackgroundMode::SignatureGrid => BackgroundMode::OilPaintDrip,
                                BackgroundMode::OilPaintDrip => BackgroundMode::SignatureGrid,
                            };
                            view.config.save();
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .id("win-min")
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(42.0))
                        .h_full()
                        .hover(|s| s.bg(rgba(0xffffff14)))
                        .window_control_area(WindowControlArea::Min)
                        .on_mouse_down(MouseButton::Left, |_, window, _| {
                            window.minimize_window();
                        })
                        .child(
                            Icon::empty()
                                .path("icons/dash-lg.svg")
                                .size(px(12.0))
                                .text_color(rgb(theme::TEXT_SECONDARY)),
                        ),
                )
                .child(
                    div()
                        .id("win-max")
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(42.0))
                        .h_full()
                        .hover(|s| s.bg(rgba(0xffffff14)))
                        .window_control_area(WindowControlArea::Max)
                        .on_mouse_down(MouseButton::Left, |_, window, _| {
                            window.zoom_window();
                        })
                        .child(
                            Icon::empty()
                                .path("icons/square.svg")
                                .size(px(11.0))
                                .text_color(rgb(theme::TEXT_SECONDARY)),
                        ),
                )
                .child(
                    div()
                        .id("win-close")
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(42.0))
                        .h_full()
                        .hover(|s| s.bg(rgb(0xe81123)))
                        .window_control_area(WindowControlArea::Close)
                        .on_mouse_down(MouseButton::Left, |_, window, _| {
                            window.remove_window();
                        })
                        .child(
                            Icon::empty()
                                .path("icons/x-lg.svg")
                                .size(px(12.0))
                                .text_color(rgb(theme::TEXT_SECONDARY)),
                        ),
                ),
        )
}

pub fn find_active_line(lines: &[crate::model::LyricLine], pos: f32) -> Option<usize> {
    let mut best = None;
    for (i, line) in lines.iter().enumerate() {
        if pos >= line.start_secs {
            best = Some(i);
        } else {
            break;
        }
    }
    best
}

fn decode_cover_image(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let img = image::load_from_memory(bytes).ok()?;
    let mut rgba = img.resize(256, 256, image::imageops::FilterType::Triangle).to_rgba8();
    // GPUI RenderImage expects BGRA pixel order
    for px in rgba.pixels_mut() {
        px.0.swap(0, 2);
    }
    let frame = image::Frame::new(rgba);
    Some(Arc::new(RenderImage::new(vec![frame])))
}

fn default_palette() -> Vec<u32> {
    vec![0xff7300, 0xf27630, 0xd95d1e, 0xb45309, 0x9a3412, 0xfbbf24]
}

fn extract_cover_palette(cover_bytes: Option<&[u8]>) -> Vec<u32> {
    let Some(bytes) = cover_bytes else {
        return default_palette();
    };
    let Ok(img) = image::load_from_memory(bytes) else {
        return default_palette();
    };
    let small = img
        .resize_exact(6, 1, image::imageops::FilterType::Triangle)
        .to_rgb8();
    let mut colors: Vec<u32> = small
        .pixels()
        .map(|px| {
            let r = (px[0] as u32).max(24);
            let g = (px[1] as u32).max(16);
            let b = (px[2] as u32).max(16);
            (r << 16) | (g << 8) | b
        })
        .collect();
    if colors.is_empty() {
        colors = default_palette();
    }
    colors
}

fn compute_ambient_color(cover_bytes: Option<&[u8]>) -> u32 {
    let fallback = 0x2a140a_u32;
    let Some(bytes) = cover_bytes else {
        return fallback;
    };
    let Ok(img) = image::load_from_memory(bytes) else {
        return fallback;
    };
    let small = img
        .resize_exact(8, 8, image::imageops::FilterType::Triangle)
        .to_rgba8();
    let (mut r, mut g, mut b, mut count) = (0u32, 0u32, 0u32, 0u32);
    for px in small.pixels() {
        r += px[0] as u32;
        g += px[1] as u32;
        b += px[2] as u32;
        count += 1;
    }
    if count == 0 {
        return fallback;
    }
    let dr = ((r / count) as f32 * 0.35).clamp(16.0, 95.0) as u32;
    let dg = ((g / count) as f32 * 0.30).clamp(12.0, 70.0) as u32;
    let db = ((b / count) as f32 * 0.25).clamp(10.0, 60.0) as u32;
    (dr << 16) | (dg << 8) | db
}

pub fn format_time(secs: f32) -> String {
    let total = secs.max(0.0) as u32;
    format!("{:02}:{:02}", total / 60, total % 60)
}
