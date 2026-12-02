pub mod bottom_bar;
pub mod explorer;
pub mod library;
pub mod lyrics_view;
pub mod theme;

use crate::model::{AppConfig, FolderNode, Lyrics, RightTab, Track, ViewMode};
use crate::player::AudioPlayer;
use crate::scanner;
use gpui::*;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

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
    pub ambient_color: u32,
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
            ambient_color: 0x2a140a,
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
        let finished = self
            .current_track
            .is_some()
            && self.player.as_ref().map(|p| p.is_finished()).unwrap_or(false);
        if finished {
            self.play_next();
            cx.notify();
            return;
        }

        if self.fullscreen_lyrics && self.current_lyrics.is_synced && !self.current_lyrics.lines.is_empty() {
            let pos = self.position_secs();
            let active_idx = find_active_line(&self.current_lyrics.lines, pos);
            if self.lyrics_line_anim.len() != self.current_lyrics.lines.len() {
                self.lyrics_line_anim = vec![0.0; self.current_lyrics.lines.len()];
            }
            let dt = 0.016_f32;
            let line_spacing = 54.0_f32;
            if let Some(idx) = active_idx {
                let target_scroll = ((idx as f32) * line_spacing - 180.0).max(0.0);
                let alpha = 1.0 - (-8.0 * dt).exp();
                self.lyrics_scroll_y += (target_scroll - self.lyrics_scroll_y) * alpha;
            }
            for (idx, anim) in self.lyrics_line_anim.iter_mut().enumerate() {
                let target = if active_idx == Some(idx) { 1.0 } else { 0.0 };
                *anim += (target - *anim) * (1.0 - (-10.0 * dt).exp());
            }
        }

        if self.is_playing() || self.fullscreen_lyrics {
            cx.notify();
        }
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
                self.lyrics_scroll_y = 0.0;
                self.lyrics_line_anim = vec![0.0; self.current_lyrics.lines.len()];
                self.ambient_color = compute_ambient_color(track.cover_art.as_deref());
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
}

impl Render for ScrawnyPlayerView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.fullscreen_lyrics {
            return lyrics_view::render(self, cx).into_any_element();
        }

        div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(theme::BG_BLACK))
            .text_color(rgb(theme::TEXT_PRIMARY))
            .child(scrawny_site_background())
            .child(render_transparent_titlebar("ScrawnyPlayer"))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .child(explorer::render(self, cx))
                    .child(library::render(self, cx)),
            )
            .child(bottom_bar::render(self, cx))
            .into_any_element()
    }
}

fn scrawny_site_background() -> impl IntoElement {
    canvas(
        |_bounds, _window, _cx| (),
        |bounds, _, window, _cx| {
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
            // Subtle top orange ambient glow
            window.paint_quad(fill(
                Bounds::new(bounds.origin, size(bounds.size.width, px(160.0))),
                rgba(0xff730014),
            ));
        },
    )
    .absolute()
    .inset_0()
}

fn render_transparent_titlebar(title: &str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(32.0))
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
                .child(
                    div()
                        .id("win-min")
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(46.0))
                        .h_full()
                        .text_sm()
                        .text_color(rgb(theme::TEXT_SECONDARY))
                        .hover(|s| s.bg(rgba(0xffffff14)).text_color(rgb(theme::TEXT_PRIMARY)))
                        .window_control_area(WindowControlArea::Min)
                        .on_mouse_down(MouseButton::Left, |_, window, _| {
                            window.minimize_window();
                        })
                        .child("─"),
                )
                .child(
                    div()
                        .id("win-max")
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(46.0))
                        .h_full()
                        .text_sm()
                        .text_color(rgb(theme::TEXT_SECONDARY))
                        .hover(|s| s.bg(rgba(0xffffff14)).text_color(rgb(theme::TEXT_PRIMARY)))
                        .window_control_area(WindowControlArea::Max)
                        .on_mouse_down(MouseButton::Left, |_, window, _| {
                            window.zoom_window();
                        })
                        .child("☐"),
                )
                .child(
                    div()
                        .id("win-close")
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(46.0))
                        .h_full()
                        .text_sm()
                        .text_color(rgb(theme::TEXT_SECONDARY))
                        .hover(|s| s.bg(rgb(0xe81123)).text_color(rgb(theme::TEXT_PRIMARY)))
                        .window_control_area(WindowControlArea::Close)
                        .on_mouse_down(MouseButton::Left, |_, window, _| {
                            window.remove_window();
                        })
                        .child("✕"),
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
