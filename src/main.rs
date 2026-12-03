#![windows_subsystem = "windows"]

mod lyrics;
mod model;
mod online_lyrics;
mod player;
mod scanner;
mod stable_ts;
mod ui;

use gpui::*;
use gpui_component::{Root, Theme, ThemeMode};
use ui::ScrawnyPlayerView;

struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<std::borrow::Cow<'static, [u8]>>> {
        let bytes: Option<&'static [u8]> = match path {
            "icons/play-fill.svg" => Some(include_bytes!("../assets/icons/bootstrap/play-fill.svg")),
            "icons/pause-fill.svg" => Some(include_bytes!("../assets/icons/bootstrap/pause-fill.svg")),
            "icons/skip-start-fill.svg" => Some(include_bytes!("../assets/icons/bootstrap/skip-start-fill.svg")),
            "icons/skip-end-fill.svg" => Some(include_bytes!("../assets/icons/bootstrap/skip-end-fill.svg")),
            "icons/folder-plus.svg" => Some(include_bytes!("../assets/icons/bootstrap/folder-plus.svg")),
            "icons/folder2-open.svg" => Some(include_bytes!("../assets/icons/bootstrap/folder2-open.svg")),
            "icons/list-ul.svg" => Some(include_bytes!("../assets/icons/bootstrap/list-ul.svg")),
            "icons/grid-fill.svg" => Some(include_bytes!("../assets/icons/bootstrap/grid-fill.svg")),
            "icons/volume-down-fill.svg" => Some(include_bytes!("../assets/icons/bootstrap/volume-down-fill.svg")),
            "icons/volume-up-fill.svg" => Some(include_bytes!("../assets/icons/bootstrap/volume-up-fill.svg")),
            "icons/chat-quote.svg" => Some(include_bytes!("../assets/icons/bootstrap/chat-quote.svg")),
            "icons/plus-lg.svg" => Some(include_bytes!("../assets/icons/bootstrap/plus-lg.svg")),
            "icons/x-lg.svg" => Some(include_bytes!("../assets/icons/bootstrap/x-lg.svg")),
            "icons/gear-fill.svg" => Some(include_bytes!("../assets/icons/bootstrap/gear-fill.svg")),
            "icons/dash-lg.svg" => Some(include_bytes!("../assets/icons/bootstrap/dash-lg.svg")),
            "icons/square.svg" => Some(include_bytes!("../assets/icons/bootstrap/square.svg")),
            _ => None,
        };
        Ok(bytes.map(std::borrow::Cow::Borrowed))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

fn main() {
    Application::new()
        .with_assets(AppAssets)
        .run(|cx: &mut App| {
            gpui_component::init(cx);
            Theme::change(ThemeMode::Dark, None, cx);

            let bounds = Bounds::centered(None, size(px(1120.0), px(720.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(760.0), px(500.0))),
                titlebar: Some(TitlebarOptions {
                    title: Some("ScrawnyPlayer".into()),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                ..Default::default()
            };

            cx.open_window(options, |window, cx| {
                let view = cx.new(ScrawnyPlayerView::new);
                cx.new(|cx| Root::new(view, window, cx))
            })
            .expect("Open ScrawnyPlayer window");
        });
}
