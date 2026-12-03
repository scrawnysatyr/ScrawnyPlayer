use crate::model::{LyricLine, LyricsAnim, LyricsScrollMode};
use crate::ui::theme;
use crate::ui::{find_active_line, ScrawnyPlayerView};
use gpui::*;
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{Disableable as _, Icon, Sizable as _};

pub fn render(view: &ScrawnyPlayerView, cx: &mut Context<ScrawnyPlayerView>) -> impl IntoElement {
    let pos = (view.position_secs() + view.config.lyrics_offset_secs).max(0.0);
    let is_synced = view.current_lyrics.is_synced;
    let has_word_sync = view.current_lyrics.has_word_sync;
    let active_idx = if is_synced {
        find_active_line(&view.current_lyrics.lines, pos)
    } else {
        None
    };

    let anim_mode = view.config.lyrics_anim;
    let scroll_mode = view.config.lyrics_scroll_mode;
    let is_falling_mode = is_synced && anim_mode == LyricsAnim::Falling;

    let mode_label = match anim_mode {
        LyricsAnim::Static => "STATIC",
        LyricsAnim::Sweep => "SWEEP",
        LyricsAnim::Falling => "FALLING",
    };

    let header = div()
        .id("lyrics-top-bar")
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(56.0))
        .px(px(48.0))
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(if view.stable_ts_running {
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::ACCENT_ORANGE_BRIGHT))
                .child("● stable-ts syncing...")
                .into_any_element()
        } else if has_word_sync {
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::ACCENT_ORANGE_BRIGHT))
                .child(format!("● WORD SYNC · {}", mode_label))
                .into_any_element()
        } else if is_synced {
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::ACCENT_ORANGE_BRIGHT))
                .child(format!("● SYNCED LYRICS · {}", mode_label))
                .into_any_element()
        } else {
            div().into_any_element()
        })
        .child(
            div()
                .id("lyrics-header-controls")
                .flex()
                .items_center()
                .gap(px(8.0))
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(2.0))
                        .p(px(3.0))
                        .rounded(px(8.0))
                        .bg(rgba(0xffffff0f))
                        .border_1()
                        .border_color(rgba(0xffffff20))
                        .child({
                            let mut btn = Button::new("lyrics-mode-free")
                                .small()
                                .label("Free")
                                .disabled(is_falling_mode);
                            if !is_falling_mode && scroll_mode == LyricsScrollMode::Free {
                                btn = btn.primary();
                            } else {
                                btn = btn.ghost();
                            }
                            btn.on_click(cx.listener(move |view, _ev, _window, cx| {
                                cx.stop_propagation();
                                if !is_falling_mode {
                                    view.config.lyrics_scroll_mode = LyricsScrollMode::Free;
                                    view.config.save();
                                    cx.notify();
                                }
                            }))
                        })
                        .child({
                            let mut btn = Button::new("lyrics-mode-center").small().label("Center");
                            if is_falling_mode || scroll_mode == LyricsScrollMode::Center {
                                btn = btn.primary();
                            } else {
                                btn = btn.ghost();
                            }
                            btn.on_click(cx.listener(|view, _ev, _window, cx| {
                                cx.stop_propagation();
                                view.config.lyrics_scroll_mode = LyricsScrollMode::Center;
                                view.config.save();
                                cx.notify();
                            }))
                        }),
                )
                .child(
                    Button::new("lyrics-lrc-panel-btn")
                        .ghost()
                        .icon(Icon::empty().path("icons/list-ul.svg"))
                        .on_click(cx.listener(|view, _ev, _window, cx| {
                            cx.stop_propagation();
                            view.lrc_panel_open = !view.lrc_panel_open;
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("close-lyrics-btn")
                        .ghost()
                        .icon(Icon::empty().path("icons/x-lg.svg"))
                        .on_click(cx.listener(|view, _ev, _window, cx| {
                            cx.stop_propagation();
                            view.fullscreen_lyrics = false;
                            cx.notify();
                        })),
                ),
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
    } else if is_falling_mode {
        render_falling_stage(view, active_idx, pos, cx).into_any_element()
    } else {
        let base_scale = view.config.lyrics_scale;
        let hl_scale = view.config.lyrics_hl_scale;
        let non_hl_scale = view.config.lyrics_non_hl_scale;

        let vp_bounds_store = view.lyrics_viewport_bounds.clone();
        let active_bounds_store = view.active_lyric_bounds.clone();
        let vp_h = view
            .lyrics_viewport_bounds
            .lock()
            .unwrap()
            .map(|b| f32::from(b.size.height))
            .unwrap_or(520.0);

        let lines_elements: Vec<AnyElement> = view
            .current_lyrics
            .lines
            .iter()
            .enumerate()
            .map(|(idx, line)| {
                let is_active = active_idx == Some(idx);
                let is_past = active_idx.map(|a| idx < a).unwrap_or(false);
                let anim = view.lyrics_line_anim.get(idx).copied().unwrap_or(0.0);
                let scale_factor = match anim_mode {
                    LyricsAnim::Static => {
                        if is_active {
                            hl_scale
                        } else {
                            non_hl_scale
                        }
                    }
                    LyricsAnim::Sweep | LyricsAnim::Falling => {
                        non_hl_scale + (hl_scale - non_hl_scale) * anim
                    }
                };
                let font_size = (28.0 * base_scale * scale_factor).clamp(14.0, 64.0);
                let line_start = (line.start_secs - view.config.lyrics_offset_secs).max(0.0);

                let content: AnyElement = if is_active && !line.words.is_empty() && is_synced {
                    match anim_mode {
                        LyricsAnim::Static => render_word_static_line(line, pos, font_size),
                        _ => render_word_sweep_line(line, pos, font_size),
                    }
                } else {
                    let alpha = if is_active {
                        1.0
                    } else if is_past {
                        (0.22 + 0.78 * anim).clamp(0.18, 1.0)
                    } else {
                        (0.32 + 0.68 * anim).clamp(0.28, 1.0)
                    };
                    let mut color: Hsla = rgb(theme::TEXT_PRIMARY).into();
                    color.a = alpha;
                    div()
                        .text_size(px(font_size))
                        .font_weight(FontWeight::BOLD)
                        .text_color(color)
                        .child(line.text.clone())
                        .into_any_element()
                };

                let mut row = div()
                    .id(SharedString::from(format!("lyric-line-{}", idx)))
                    .relative()
                    .py(px(4.0 * base_scale))
                    .px(px(10.0))
                    .rounded(px(theme::RADIUS_CONTROL))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgba(0xffffff10)))
                    .on_click(cx.listener(move |view, _ev, _window, cx| {
                        if is_synced && let Some(player) = &view.player {
                            view.falling_out_lines.clear();
                            view.fallen_lines.clear();
                            player.seek(line_start);
                            cx.notify();
                        }
                    }))
                    .child(content);

                if is_active {
                    let store = active_bounds_store.clone();
                    row = row.child(
                        canvas(
                            |_bounds, _window, _cx| (),
                            move |bounds, _, _window, _cx| {
                                if let Ok(mut g) = store.lock() {
                                    *g = Some(bounds);
                                }
                            },
                        )
                        .absolute()
                        .inset_0(),
                    );
                }

                row.into_any_element()
            })
            .collect();

        div()
            .id("lyrics-scroll-container")
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .overflow_hidden()
            .on_scroll_wheel(cx.listener(|view, ev: &ScrollWheelEvent, _window, cx| {
                let delta_y = f32::from(ev.delta.pixel_delta(px(32.0)).y);
                if delta_y.abs() > 0.1 {
                    if view.config.lyrics_scroll_mode != LyricsScrollMode::Free {
                        view.config.lyrics_scroll_mode = LyricsScrollMode::Free;
                        view.config.save();
                    }
                    view.lyrics_scroll_y = (view.lyrics_scroll_y - delta_y).max(0.0);
                    cx.notify();
                }
            }))
            .child(
                canvas(
                    |_bounds, _window, _cx| (),
                    move |bounds, _, _window, _cx| {
                        if let Ok(mut g) = vp_bounds_store.lock() {
                            *g = Some(bounds);
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .pt(px(vp_h * 0.45))
                    .pb(px(vp_h * 0.45))
                    .mt(px(-view.lyrics_scroll_y))
                    .children(lines_elements),
            )
            .into_any_element()
    };

    div()
        .id("fullscreen-lyrics-root")
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .w_full()
        .px(px(48.0))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(lyrics_col),
        )
        .child(header)
}

/// Sweeping mode from `lyrics-ext`: true left-to-right karaoke fill per word.
fn render_word_sweep_line(line: &LyricLine, pos: f32, font_size: f32) -> AnyElement {
    let word_spans = line.words.iter().map(|word| {
        let dur = (word.end_secs - word.start_secs).max(0.05);
        let p = ((pos - word.start_secs) / dur).clamp(0.0, 1.0);
        let mut dim_color: Hsla = rgb(theme::TEXT_PRIMARY).into();
        dim_color.a = 0.35;
        let fill_color: Hsla = if pos >= word.start_secs && pos < word.end_secs {
            rgb(theme::ACCENT_ORANGE_BRIGHT).into()
        } else {
            rgb(theme::TEXT_PRIMARY).into()
        };

        div()
            .relative()
            .child(
                div()
                    .text_size(px(font_size))
                    .font_weight(FontWeight::BOLD)
                    .text_color(dim_color)
                    .whitespace_nowrap()
                    .child(word.text.clone()),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .bottom_0()
                    .w(relative(p))
                    .overflow_hidden()
                    .child(
                        div()
                            .text_size(px(font_size))
                            .font_weight(FontWeight::BOLD)
                            .text_color(fill_color)
                            .whitespace_nowrap()
                            .child(word.text.clone()),
                    ),
            )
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

/// Static mode: instant highlight per word with no sweep interpolation.
fn render_word_static_line(line: &LyricLine, pos: f32, font_size: f32) -> AnyElement {
    let word_spans = line.words.iter().map(|word| {
        let color: Hsla = if pos >= word.start_secs && pos < word.end_secs {
            rgb(theme::ACCENT_ORANGE_BRIGHT).into()
        } else if pos >= word.end_secs {
            rgb(theme::TEXT_PRIMARY).into()
        } else {
            let mut c: Hsla = rgb(theme::TEXT_PRIMARY).into();
            c.a = 0.35;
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

/// Falling mode from `lyrics-ext`:
/// - Past and next lines are hidden.
/// - Word-synced: each word falls in 0.75s before `start_secs` from `-220px` with cubic ease-out.
/// - Line-synced: the whole line falls in over 0.55s from `-220px` with cubic ease-out.
/// - Exiting lines drop `p^2 * 280px` over 0.85s and fade out.
fn render_falling_stage(
    view: &ScrawnyPlayerView,
    active_idx: Option<usize>,
    pos: f32,
    cx: &mut Context<ScrawnyPlayerView>,
) -> impl IntoElement {
    let base_scale = view.config.lyrics_scale;
    let hl_scale = view.config.lyrics_hl_scale;
    let font_size = (32.0 * base_scale * hl_scale).clamp(16.0, 68.0);
    let fall_lead = 0.75_f32;
    let fall_dur = 0.85_f32;
    let vp_bounds_store = view.lyrics_viewport_bounds.clone();
    let vp_h = view
        .lyrics_viewport_bounds
        .lock()
        .unwrap()
        .map(|b| f32::from(b.size.height))
        .unwrap_or(520.0);
    let stage_top = (vp_h * 0.42).max(80.0);

    let mut stage_children: Vec<AnyElement> = Vec::new();
    stage_children.push(
        canvas(
            |_bounds, _window, _cx| (),
            move |bounds, _, _window, _cx| {
                if let Ok(mut g) = vp_bounds_store.lock() {
                    *g = Some(bounds);
                }
            },
        )
        .absolute()
        .inset_0()
        .into_any_element(),
    );

    // 1. Render any falling-out lines (works for both word-synced and line-synced)
    for (&line_idx, &start_instant) in &view.falling_out_lines {
        if let Some(line) = view.current_lyrics.lines.get(line_idx) {
            let elapsed = start_instant.elapsed().as_secs_f32();
            let p = (elapsed / fall_dur).clamp(0.0, 1.0);
            let drop_y = p * p * 280.0;
            let op = (1.0 - p * 1.4).clamp(0.0, 1.0);
            let mut color: Hsla = rgb(theme::TEXT_PRIMARY).into();
            color.a = op;

            let els: Vec<AnyElement> = if line.words.is_empty() {
                vec![
                    div()
                        .text_size(px(font_size))
                        .font_weight(FontWeight::BOLD)
                        .text_color(color)
                        .mt(px(drop_y))
                        .child(line.text.clone())
                        .into_any_element(),
                ]
            } else {
                line.words
                    .iter()
                    .map(|w| {
                        div()
                            .text_size(px(font_size))
                            .font_weight(FontWeight::BOLD)
                            .text_color(color)
                            .mt(px(drop_y))
                            .child(w.text.clone())
                            .into_any_element()
                    })
                    .collect()
            };

            stage_children.push(
                div()
                    .absolute()
                    .top(px(stage_top))
                    .left_0()
                    .right_0()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap_x(px(8.0))
                    .gap_y(px(4.0))
                    .children(els)
                    .into_any_element(),
            );
        }
    }

    // 2. Render active line with falling entrance (hidden past/next lines)
    if let Some(idx) = active_idx
        && let Some(line) = view.current_lyrics.lines.get(idx)
        && !view.falling_out_lines.contains_key(&idx)
        && !view.fallen_lines.contains(&idx)
    {
        let line_start = (line.start_secs - view.config.lyrics_offset_secs).max(0.0);
        let word_els: Vec<AnyElement> = if line.words.is_empty() {
            let since_start = (pos - line.start_secs).max(0.0);
            let line_fall_dur = 0.55_f32;
            let prog = (since_start / line_fall_dur).clamp(0.0, 1.0);
            let ease = 1.0 - (1.0 - prog).powi(3);
            let y_offset = (1.0 - ease) * -220.0;
            let op = (prog * 1.8).min(1.0);
            let mut color: Hsla = rgb(theme::TEXT_PRIMARY).into();
            color.a = op;
            vec![
                div()
                    .text_size(px(font_size))
                    .font_weight(FontWeight::BOLD)
                    .text_color(color)
                    .mt(px(y_offset))
                    .child(line.text.clone())
                    .into_any_element(),
            ]
        } else {
            line.words
                .iter()
                .map(|w| {
                    let delta = w.start_secs - pos;
                    let (y_offset, color) = if delta > fall_lead {
                        let mut c: Hsla = rgb(theme::TEXT_PRIMARY).into();
                        c.a = 0.0;
                        (-220.0_f32, c)
                    } else if delta > 0.0 {
                        let prog = 1.0 - (delta / fall_lead);
                        let ease = 1.0 - (1.0 - prog).powi(3);
                        let y = (1.0 - ease) * -220.0;
                        let op = (prog * 1.8).min(1.0);
                        let mut c: Hsla = rgb(theme::TEXT_PRIMARY).into();
                        c.a = op * 0.7;
                        (y, c)
                    } else if pos < w.end_secs {
                        let c: Hsla = rgb(theme::ACCENT_ORANGE_BRIGHT).into();
                        (0.0, c)
                    } else {
                        let c: Hsla = rgb(theme::TEXT_PRIMARY).into();
                        (0.0, c)
                    };

                    div()
                        .text_size(px(font_size))
                        .font_weight(FontWeight::BOLD)
                        .text_color(color)
                        .mt(px(y_offset))
                        .child(w.text.clone())
                        .into_any_element()
                })
                .collect()
        };

        stage_children.push(
            div()
                .id(SharedString::from(format!("falling-line-{}", idx)))
                .absolute()
                .top(px(stage_top))
                .left_0()
                .right_0()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap_x(px(8.0))
                .gap_y(px(4.0))
                .cursor_pointer()
                .on_click(cx.listener(move |view, _ev, _window, cx| {
                    if let Some(player) = &view.player {
                        view.falling_out_lines.clear();
                        view.fallen_lines.clear();
                        player.seek(line_start);
                        cx.notify();
                    }
                }))
                .children(word_els)
                .into_any_element(),
        );
    }

    div()
        .id("falling-lyrics-stage")
        .relative()
        .flex_1()
        .h_full()
        .overflow_hidden()
        .children(stage_children)
}
