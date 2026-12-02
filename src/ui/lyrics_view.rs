use crate::model::LyricLine;
use crate::ui::library::render_cover;
use crate::ui::theme;
use crate::ui::{ScrawnyPlayerView, find_active_line, format_time};
use gpui::*;

pub fn render(view: &ScrawnyPlayerView, cx: &mut Context<ScrawnyPlayerView>) -> impl IntoElement {
    let pos = view.position_secs();
    let is_synced = view.current_lyrics.is_synced;
    let active_idx = if is_synced {
        find_active_line(&view.current_lyrics.lines, pos)
    } else {
        None
    };

    let header = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .w_full()
        .child(if view.current_lyrics.has_word_sync {
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::ACCENT_ORANGE_BRIGHT))
                .child("● WORD SYNC")
                .into_any_element()
        } else if is_synced {
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::ACCENT_ORANGE_BRIGHT))
                .child("● SYNCED LYRICS")
                .into_any_element()
        } else {
            div().into_any_element()
        })
        .child(
            div()
                .id("close-lyrics-btn")
                .px(px(12.0))
                .py(px(6.0))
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
                .text_color(rgb(theme::TEXT_PRIMARY))
                .child("✕ Close")
                .on_click(cx.listener(|view, _ev, _window, cx| {
                    view.fullscreen_lyrics = false;
                    cx.notify();
                })),
        );

    let left_col = div()
        .flex()
        .flex_col()
        .justify_center()
        .w(px(340.0))
        .h_full()
        .gap(px(14.0))
        .child(if let Some(track) = &view.current_track {
            let dur = track.duration_secs.max(1.0);
            let progress = (pos / dur).clamp(0.0, 1.0);
            let paused = view.is_paused();

            div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .w(px(268.0))
                        .h(px(268.0))
                        .p(px(2.0))
                        .rounded(px(theme::RADIUS_CARD))
                        .border_2()
                        .border_color(rgb(theme::TEXT_PRIMARY))
                        .child(render_cover(view, track, 260.0, theme::RADIUS_CARD - 2.0)),
                )
                .child(
                    div()
                        .text_xl()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(theme::TEXT_PRIMARY))
                        .child(track.title.clone()),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(theme::TEXT_SECONDARY))
                        .child(format!("{} — {}", track.artist, track.album)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .pt(px(6.0))
                        .child(
                            div()
                                .w(px(268.0))
                                .h(px(6.0))
                                .rounded(px(3.0))
                                .bg(rgba(0xffffff33))
                                .child(
                                    div()
                                        .h_full()
                                        .w(relative(progress))
                                        .rounded(px(3.0))
                                        .bg(rgb(theme::ACCENT_ORANGE_BRIGHT)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .justify_between()
                                .w(px(268.0))
                                .text_xs()
                                .text_color(rgb(theme::TEXT_SECONDARY))
                                .child(format_time(pos))
                                .child(format_time(dur)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .id("fs-prev")
                                .px(px(12.0))
                                .py(px(6.0))
                                .rounded(px(theme::RADIUS_CONTROL))
                                .bg(rgb(theme::ELEVATED_DARK))
                                .border_1()
                                .border_color(rgb(theme::BORDER_DARK))
                                .hover(|s| s.border_color(rgb(theme::ACCENT_ORANGE)))
                                .cursor_pointer()
                                .text_xs()
                                .child("⏮ Prev")
                                .on_click(cx.listener(|view, _ev, _window, cx| {
                                    view.play_prev();
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .id("fs-toggle")
                                .px(px(14.0))
                                .py(px(6.0))
                                .rounded(px(theme::RADIUS_CONTROL))
                                .bg(rgb(theme::ACCENT_ORANGE))
                                .hover(|s| s.bg(rgb(theme::ACCENT_ORANGE_BRIGHT)))
                                .cursor_pointer()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(if paused { "▶ Play" } else { "⏸ Pause" })
                                .on_click(cx.listener(|view, _ev, _window, cx| {
                                    if let Some(player) = &view.player {
                                        player.toggle_pause();
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .id("fs-next")
                                .px(px(12.0))
                                .py(px(6.0))
                                .rounded(px(theme::RADIUS_CONTROL))
                                .bg(rgb(theme::ELEVATED_DARK))
                                .border_1()
                                .border_color(rgb(theme::BORDER_DARK))
                                .hover(|s| s.border_color(rgb(theme::ACCENT_ORANGE)))
                                .cursor_pointer()
                                .text_xs()
                                .child("⏭ Next")
                                .on_click(cx.listener(|view, _ev, _window, cx| {
                                    view.play_next();
                                    cx.notify();
                                })),
                        ),
                )
                .into_any_element()
        } else {
            div()
                .text_base()
                .text_color(rgb(theme::TEXT_MUTED))
                .child("No track selected")
                .into_any_element()
        });

    let right_col = if view.current_lyrics.lines.is_empty() {
        div()
            .flex()
            .flex_1()
            .items_center()
            .justify_center()
            .text_base()
            .text_color(rgb(theme::TEXT_SECONDARY))
            .child("No lyrics found for this track.\nPlace a .lrc file next to the audio file or embed lyrics.")
            .into_any_element()
    } else {
        let lines_elements: Vec<AnyElement> = view
            .current_lyrics
            .lines
            .iter()
            .enumerate()
            .map(|(idx, line)| {
                let is_active = active_idx == Some(idx);
                let anim = view.lyrics_line_anim.get(idx).copied().unwrap_or(0.0);
                let font_size = 21.0 + 8.0 * anim;
                let line_start = line.start_secs;

                let content: AnyElement = if is_active && !line.words.is_empty() && is_synced {
                    render_word_synced_line(line, pos, font_size)
                } else {
                    let alpha = (0.42 + 0.58 * anim).clamp(0.4, 1.0);
                    let mut color: Hsla = rgb(theme::TEXT_PRIMARY).into();
                    color.a = alpha;
                    div()
                        .text_size(px(font_size))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(color)
                        .child(line.text.clone())
                        .into_any_element()
                };

                div()
                    .id(SharedString::from(format!("lyric-line-{}", idx)))
                    .py(px(6.0))
                    .px(px(8.0))
                    .rounded(px(theme::RADIUS_CONTROL))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgba(0xffffff10)))
                    .on_click(cx.listener(move |view, _ev, _window, cx| {
                        if is_synced && let Some(player) = &view.player {
                            player.seek(line_start);
                            cx.notify();
                        }
                    }))
                    .child(content)
                    .into_any_element()
            })
            .collect();

        div()
            .id("lyrics-scroll-container")
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .pt(px(160.0))
                    .mt(px(-view.lyrics_scroll_y))
                    .children(lines_elements),
            )
            .into_any_element()
    };

    div()
        .flex()
        .flex_col()
        .size_full()
        .bg(rgb(view.ambient_color))
        .p(px(24.0))
        .gap(px(16.0))
        .child(header)
        .child(
            div()
                .flex()
                .flex_row()
                .flex_1()
                .min_h_0()
                .gap(px(32.0))
                .child(left_col)
                .child(right_col),
        )
}

fn render_word_synced_line(line: &LyricLine, pos: f32, font_size: f32) -> AnyElement {
    let word_spans = line.words.iter().map(|word| {
        let color: Hsla = if pos >= word.end_secs {
            rgb(theme::TEXT_PRIMARY).into()
        } else if pos >= word.start_secs {
            rgb(theme::ACCENT_ORANGE_BRIGHT).into()
        } else {
            let mut c: Hsla = rgb(theme::TEXT_PRIMARY).into();
            c.a = 0.45;
            c
        };
        div()
            .text_size(px(font_size))
            .font_weight(FontWeight::BOLD)
            .text_color(color)
            .child(word.text.clone())
    });

    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap_x(px(8.0))
        .gap_y(px(2.0))
        .children(word_spans)
        .into_any_element()
}
