use crate::ui::library::render_cover;
use crate::ui::theme;
use crate::ui::{ScrawnyPlayerView, format_time};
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
        .h(px(76.0))
        .w_full()
        .px(px(16.0))
        .bg(rgb(theme::SURFACE_DARK))
        .border_t_1()
        .border_color(rgb(theme::BORDER_DARK))
        .cursor_pointer()
        .on_click(cx.listener(|view, _ev, _window, cx| {
            view.fullscreen_lyrics = true;
            cx.notify();
        }))
        // Left: Track info
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .w(px(240.0))
                .min_w_0()
                .child(if let Some(track) = &view.current_track {
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .min_w_0()
                        .child(render_cover(view, track, 48.0, theme::RADIUS_CONTROL))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(theme::TEXT_PRIMARY))
                                        .truncate()
                                        .child(track.title.clone()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme::TEXT_MUTED))
                                        .truncate()
                                        .child(track.artist.clone()),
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
        // Center: Playback buttons + Progress bar
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.0))
                .flex_1()
                .max_w(px(520.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(control_btn("prev-btn", "⏮", cx, |view| {
                            view.play_prev();
                        }))
                        .child(
                            div()
                                .id("play-pause-btn")
                                .px(px(12.0))
                                .py(px(5.0))
                                .rounded(px(theme::RADIUS_CONTROL))
                                .bg(rgb(theme::ACCENT_ORANGE))
                                .hover(|s| s.bg(rgb(theme::ACCENT_ORANGE_BRIGHT)))
                                .cursor_pointer()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme::TEXT_PRIMARY))
                                .child(if paused { "▶" } else { "⏸" })
                                .on_click(cx.listener(|view, _ev, _window, cx| {
                                    cx.stop_propagation();
                                    if let Some(player) = &view.player {
                                        player.toggle_pause();
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(control_btn("next-btn", "⏭", cx, |view| {
                            view.play_next();
                        })),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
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
                                .flex_1()
                                .h(px(6.0))
                                .rounded(px(3.0))
                                .bg(rgb(theme::ELEVATED_DARK))
                                .border_1()
                                .border_color(rgb(theme::BORDER_DARK))
                                .cursor_pointer()
                                .on_click(cx.listener(|view, _ev, _window, cx| {
                                    cx.stop_propagation();
                                    // Clicking seek bar advances by +10s for quick scrub without slider drag state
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
                                        .bg(rgb(theme::ACCENT_ORANGE)),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme::TEXT_MUTED))
                                .child(format_time(dur)),
                        ),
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
                .w(px(220.0))
                .child(control_btn("vol-down", "🔉", cx, |view| {
                    let v = view.volume() - 0.1;
                    view.set_volume(v);
                }))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme::TEXT_SECONDARY))
                        .child(format!("{}%", (vol * 100.0).round() as u32)),
                )
                .child(control_btn("vol-up", "🔊", cx, |view| {
                    let v = view.volume() + 0.1;
                    view.set_volume(v);
                }))
                .child(
                    div()
                        .id("open-lyrics-btn")
                        .px(px(10.0))
                        .py(px(5.0))
                        .rounded(px(theme::RADIUS_CONTROL))
                        .bg(rgb(theme::ELEVATED_DARK))
                        .border_1()
                        .border_color(rgb(theme::BORDER_DARK))
                        .hover(|s| {
                            s.bg(rgb(theme::ACTIVE_TINT))
                                .border_color(rgb(theme::ACCENT_ORANGE))
                        })
                        .cursor_pointer()
                        .text_xs()
                        .child("⛶ Lyrics")
                        .on_click(cx.listener(|view, _ev, _window, cx| {
                            cx.stop_propagation();
                            view.fullscreen_lyrics = true;
                            cx.notify();
                        })),
                ),
        )
}

fn control_btn(
    id: &'static str,
    label: &'static str,
    cx: &mut Context<ScrawnyPlayerView>,
    on_press: impl Fn(&mut ScrawnyPlayerView) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(8.0))
        .py(px(5.0))
        .rounded(px(theme::RADIUS_CONTROL))
        .bg(rgb(theme::ELEVATED_DARK))
        .border_1()
        .border_color(rgb(theme::BORDER_DARK))
        .hover(|s| {
            s.bg(rgb(theme::HOVER_DARK))
                .border_color(rgb(theme::ACCENT_ORANGE))
        })
        .cursor_pointer()
        .text_xs()
        .text_color(rgb(theme::TEXT_PRIMARY))
        .child(label)
        .on_click(cx.listener(move |view, _ev, _window, cx| {
            cx.stop_propagation();
            on_press(view);
            cx.notify();
        }))
}
