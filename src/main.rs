#![windows_subsystem = "windows"]

mod lyrics;
mod model;
mod player;
mod scanner;
mod ui;

use gpui::*;
use ui::ScrawnyPlayerView;

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1120.0), px(720.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(760.0), px(500.0))),
            titlebar: Some(TitlebarOptions {
                title: Some("ScrawnyPlayer".into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            ..Default::default()
        };

        cx.open_window(options, |_window, cx| cx.new(ScrawnyPlayerView::new))
            .expect("Open ScrawnyPlayer window");
    });
}
