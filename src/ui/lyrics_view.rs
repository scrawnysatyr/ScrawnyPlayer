use crate::model::LyricLine;
use crate::ui::theme;
use crate::ui::{find_active_line, ScrawnyPlayerView};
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

    let lyrics_col = if view.current_lyrics.lines.is_empty() {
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

    let slide = view.lyrics_slide_anim.clamp(0.0, 1.0);
    div()
        .id("fullscreen-lyrics-root")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .w_full()
        .px(px(48.0))
        .pt(px(20.0 + (1.0 - slide) * 56.0))
        .pb(px(20.0))
        .gap(px(16.0))
        .child(header)
        .child(
            div()
                .flex()
                .flex_row()
                .flex_1()
                .min_h_0()
                .w_full()
                .max_w(px(760.0))
                .mx_auto()
                .child(lyrics_col),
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
