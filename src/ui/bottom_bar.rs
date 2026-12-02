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

    div()
        .id("bottom-player-bar")
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .h(px(80.0))
        .w_full()
        .px(px(18.0))
        .bg(rgba(0x0c0c0de6))
        .border_t_1()
        .border_color(rgb(theme::BORDER_DARK))
        .cursor_pointer()
        .on_click(cx.listener(|view, _ev, _window, cx| {
            view.fullscreen_lyrics = !view.fullscreen_lyrics;
            cx.notify();
        }))
        // Left: Track info
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .w(px(250.0))
                .min_w_0()
                .child(if let Some(track) = &view.current_track {
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(12.0))
                        .min_w_0()
                        .child(render_cover(view, track, 48.0, theme::RADIUS_CARD))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(theme::TEXT_PRIMARY))
                                        .truncate()
                                        .child(track.title.clone()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme::TEXT_MUTED))
                                        .truncate()
                                        .child(format!("{} · {}", track.artist, track.album)),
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
        // Center: Progress bar + Transport controls (White & Orange card aesthetic)
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.0))
                .flex_1()
                .max_w(px(520.0))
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
                                .child(format_time(pos)),
                        )
                        .child(
                            div()
                                .id("seek-track-bar")
                                .relative()
                                .flex_1()
                                .h(px(5.0))
                                .rounded(px(3.0))
                                .bg(rgb(theme::ELEVATED_DARK))
                                .border_1()
                                .border_color(rgb(theme::BORDER_DARK))
                                .cursor_pointer()
                                .on_click(cx.listener(|view, _ev, _window, cx| {
                                    cx.stop_propagation();
                                    if let Some(player) = &view.player {
                                        let next = (player.position_secs() + 10.0).min(
                                            view.current_track
                                                .as_ref()
                                                .map(|t| t.duration_secs)
                                                .unwrap_or(0.0),
                                        );
                                        player.seek(next);
                                    }
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .h_full()
                                        .w(relative(progress))
                                        .rounded(px(3.0))
                                        .bg(rgb(theme::TEXT_PRIMARY)),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme::TEXT_MUTED))
                                .child(format_time(dur)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(14.0))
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
                ),
        )
        // Right: Volume & Lyrics button
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_end()
                .gap(px(8.0))
                .w(px(230.0))
                .child(icon_btn("vol-down", "icons/volume-down-fill.svg", cx, |view| {
                    let v = view.volume() - 0.1;
                    view.set_volume(v);
                }))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme::TEXT_SECONDARY))
                        .w(px(34.0))
                        .text_center()
                        .child(format!("{}%", (vol * 100.0).round() as u32)),
                )
                .child(icon_btn("vol-up", "icons/volume-up-fill.svg", cx, |view| {
                    let v = view.volume() + 0.1;
                    view.set_volume(v);
                }))
                .child(
                    div()
                        .id("open-lyrics-btn")
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded(px(6.0))
                        .bg(if view.fullscreen_lyrics {
                            rgb(theme::ACTIVE_TINT)
                        } else {
                            rgb(theme::ELEVATED_DARK)
                        })
                        .border_1()
                        .border_color(if view.fullscreen_lyrics {
                            rgb(theme::ACCENT_ORANGE)
                        } else {
                            rgb(theme::BORDER_DARK)
                        })
                        .hover(|s| {
                            s.bg(rgb(theme::ACTIVE_TINT))
                                .border_color(rgb(theme::ACCENT_ORANGE))
                        })
                        .cursor_pointer()
                        .text_xs()
                        .text_color(rgb(theme::TEXT_PRIMARY))
                        .child(
                            svg()
                                .path("icons/chat-quote.svg")
                                .size(px(13.0))
                                .text_color(rgb(theme::ACCENT_ORANGE)),
                        )
                        .child("Lyrics")
                        .on_click(cx.listener(|view, _ev, _window, cx| {
                            cx.stop_propagation();
                            view.fullscreen_lyrics = !view.fullscreen_lyrics;
                            cx.notify();
                        })),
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
        .w(px(30.0))
        .h(px(30.0))
        .rounded(px(6.0))
        .bg(rgb(theme::ELEVATED_DARK))
        .border_1()
        .border_color(rgb(theme::BORDER_DARK))
        .hover(|s| {
            s.bg(rgb(theme::HOVER_DARK))
                .border_color(rgb(theme::ACCENT_ORANGE))
        })
        .cursor_pointer()
        .child(
            svg()
                .path(icon_path)
                .size(px(14.0))
                .text_color(rgb(theme::TEXT_PRIMARY)),
        )
        .on_click(cx.listener(move |view, _ev, _window, cx| {
            cx.stop_propagation();
            on_press(view);
            cx.notify();
        }))
}
