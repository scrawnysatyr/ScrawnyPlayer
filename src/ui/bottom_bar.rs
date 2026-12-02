use crate::ui::library::render_cover;
use crate::ui::theme;
use crate::ui::{format_time, ScrawnyPlayerView};
use gpui::*;

pub fn render(view: &ScrawnyPlayerView, cx: &mut Context<ScrawnyPlayerView>) -> impl IntoElement {
    let pos = view.position_secs();
    let dur = view
        .current_track
        .as_ref()
        .map(|t| t.duration_secs.max(1.0))
        .unwrap_or(1.0);
    let progress = (pos / dur).clamp(0.0, 1.0);
    let vol = view.volume();
    let paused = view.is_paused();
    let seek_bounds_store = view.seek_bar_bounds.clone();
    let vol_bounds_store = view.volume_bar_bounds.clone();

    div()
        .id("bottom-player-bar")
        .flex()
        .flex_col()
        .w_full()
        .px(px(16.0))
        .pt(px(8.0))
        .pb(px(10.0))
        .gap(px(8.0))
        .bg(rgba(0x050505b0))
        .border_t_1()
        .border_color(rgba(0xffffff14))
        // Top row: Full-width clickable & draggable seek bar
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .w_full()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme::TEXT_MUTED))
                        .w(px(36.0))
                        .child(format_time(pos)),
                )
                .child(
                    div()
                        .id("seek-track-bar")
                        .relative()
                        .flex_1()
                        .h(px(16.0))
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |view, ev: &MouseDownEvent, _window, cx| {
                                cx.stop_propagation();
                                view.dragging_seek = true;
                                if let Some(b) = *view.seek_bar_bounds.lock().unwrap() {
                                    let w = f32::from(b.size.width).max(1.0);
                                    let rel =
                                        ((f32::from(ev.position.x) - f32::from(b.left())) / w)
                                            .clamp(0.0, 1.0);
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
                                }
                                cx.notify();
                            }),
                        )
                        .child(
                            canvas(
                                |_bounds, _window, _cx| (),
                                move |bounds, _, _window, _cx| {
                                    if let Ok(mut g) = seek_bounds_store.lock() {
                                        *g = Some(bounds);
                                    }
                                },
                            )
                            .absolute()
                            .inset_0(),
                        )
                        .child(
                            div()
                                .relative()
                                .w_full()
                                .h(px(4.0))
                                .rounded(px(2.0))
                                .bg(rgba(0xffffff1c))
                                .child(
                                    div()
                                        .h_full()
                                        .w(relative(progress))
                                        .rounded(px(2.0))
                                        .bg(rgb(theme::TEXT_PRIMARY)),
                                ),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme::TEXT_MUTED))
                        .w(px(36.0))
                        .text_right()
                        .child(format_time(dur)),
                ),
        )
        // Bottom row: Responsive 3-column controls
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .w_full()
                .gap(px(12.0))
                // Left: Clickable Cover + Title/Artist -> opens/closes Lyrics
                .child(
                    div()
                        .id("now-playing-lyrics-trigger")
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .flex_1()
                        .min_w_0()
                        .rounded(px(6.0))
                        .px(px(4.0))
                        .py(px(2.0))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgba(0xffffff0a)))
                        .on_click(cx.listener(|view, _ev, _window, cx| {
                            cx.stop_propagation();
                            if view.current_track.is_some() {
                                view.fullscreen_lyrics = !view.fullscreen_lyrics;
                                cx.notify();
                            }
                        }))
                        .child(if let Some(track) = &view.current_track {
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(10.0))
                                .min_w_0()
                                .child(render_cover(view, track, 44.0, theme::RADIUS_CARD))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .min_w_0()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(if view.fullscreen_lyrics {
                                                    rgb(theme::ACCENT_ORANGE_BRIGHT)
                                                } else {
                                                    rgb(theme::TEXT_PRIMARY)
                                                })
                                                .truncate()
                                                .child(track.title.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(theme::TEXT_MUTED))
                                                .truncate()
                                                .child(format!(
                                                    "{} · {}",
                                                    track.artist, track.album
                                                )),
                                        ),
                                )
                                .into_any_element()
                        } else {
                            div()
                                .text_xs()
                                .text_color(rgb(theme::TEXT_MUTED))
                                .child("No track playing")
                                .into_any_element()
                        }),
                )
                // Center: Transport buttons
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(12.0))
                        .child(icon_btn("prev-btn", "icons/skip-start-fill.svg", cx, |view| {
                            view.play_prev();
                        }))
                        .child(
                            div()
                                .id("play-pause-btn")
                                .flex()
                                .items_center()
                                .justify_center()
                                .w(px(36.0))
                                .h(px(36.0))
                                .rounded(px(8.0))
                                .bg(rgb(theme::TEXT_PRIMARY))
                                .hover(|s| s.bg(rgb(theme::ACCENT_ORANGE)))
                                .cursor_pointer()
                                .child(
                                    svg()
                                        .path(if paused {
                                            "icons/play-fill.svg"
                                        } else {
                                            "icons/pause-fill.svg"
                                        })
                                        .size(px(16.0))
                                        .text_color(rgb(theme::BG_BLACK)),
                                )
                                .on_click(cx.listener(|view, _ev, _window, cx| {
                                    cx.stop_propagation();
                                    if let Some(player) = &view.player {
                                        player.toggle_pause();
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(icon_btn("next-btn", "icons/skip-end-fill.svg", cx, |view| {
                            view.play_next();
                        })),
                )
                // Right: Volume slider
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .gap(px(8.0))
                        .flex_1()
                        .min_w_0()
                        .child(
                            svg()
                                .path("icons/volume-up-fill.svg")
                                .size(px(14.0))
                                .text_color(rgb(theme::TEXT_SECONDARY)),
                        )
                        .child(
                            div()
                                .id("volume-slider-bar")
                                .relative()
                                .w(px(96.0))
                                .h(px(16.0))
                                .flex()
                                .items_center()
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |view, ev: &MouseDownEvent, _window, cx| {
                                        cx.stop_propagation();
                                        view.dragging_volume = true;
                                        if let Some(b) = *view.volume_bar_bounds.lock().unwrap() {
                                            let w = f32::from(b.size.width).max(1.0);
                                            let rel = ((f32::from(ev.position.x)
                                                - f32::from(b.left()))
                                                / w)
                                                .clamp(0.0, 1.0);
                                            view.set_volume(rel);
                                        }
                                        cx.notify();
                                    }),
                                )
                                .child(
                                    canvas(
                                        |_bounds, _window, _cx| (),
                                        move |bounds, _, _window, _cx| {
                                            if let Ok(mut g) = vol_bounds_store.lock() {
                                                *g = Some(bounds);
                                            }
                                        },
                                    )
                                    .absolute()
                                    .inset_0(),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(4.0))
                                        .rounded(px(2.0))
                                        .bg(rgba(0xffffff1c))
                                        .child(
                                            div()
                                                .h_full()
                                                .w(relative(vol))
                                                .rounded(px(2.0))
                                                .bg(rgb(theme::ACCENT_ORANGE)),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme::TEXT_MUTED))
                                .w(px(34.0))
                                .text_right()
                                .child(format!("{}%", (vol * 100.0).round() as u32)),
                        ),
                ),
        )
}

fn icon_btn(
    id: &'static str,
    icon_path: &'static str,
    cx: &mut Context<ScrawnyPlayerView>,
    on_press: impl Fn(&mut ScrawnyPlayerView) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(28.0))
        .h(px(28.0))
        .rounded(px(6.0))
        .hover(|s| s.bg(rgba(0xffffff0f)))
        .cursor_pointer()
        .child(
            svg()
                .path(icon_path)
                .size(px(14.0))
                .text_color(rgb(theme::TEXT_SECONDARY)),
        )
        .on_click(cx.listener(move |view, _ev, _window, cx| {
            cx.stop_propagation();
            on_press(view);
            cx.notify();
        }))
}
