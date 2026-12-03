use crate::model::{BackgroundMode, LyricsAnim, LyricsScrollMode, StableTsModel};
use crate::ui::{theme, ScrawnyPlayerView};
use gpui::*;
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{Icon, Sizable as _};

pub fn render(view: &ScrawnyPlayerView, cx: &mut Context<ScrawnyPlayerView>) -> impl IntoElement {
    let cfg = &view.config;

    div()
        .id("settings-backdrop")
        .absolute()
        .inset_0()
        .occlude()
        .bg(rgba(0x00000080))
        .flex()
        .justify_end()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|view, _ev, _window, cx| {
                cx.stop_propagation();
                view.settings_open = false;
                cx.notify();
            }),
        )
        .child(
            div()
                .id("settings-drawer")
                .w(px(380.0))
                .h_full()
                .bg(rgb(theme::SURFACE_DARK))
                .border_l_1()
                .border_color(rgb(theme::BORDER_DARK))
                .flex()
                .flex_col()
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                // Header
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px(px(18.0))
                        .py(px(14.0))
                        .border_b_1()
                        .border_color(rgb(theme::BORDER_DARK))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    Icon::empty()
                                        .path("icons/gear-fill.svg")
                                        .size(px(15.0))
                                        .text_color(rgb(theme::ACCENT_ORANGE)),
                                )
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(theme::TEXT_PRIMARY))
                                        .child("Settings"),
                                ),
                        )
                        .child(
                            Button::new("settings-close-btn")
                                .ghost()
                                .small()
                                .icon(Icon::empty().path("icons/x-lg.svg"))
                                .on_click(cx.listener(|view, _ev, _window, cx| {
                                    view.settings_open = false;
                                    cx.notify();
                                })),
                        ),
                )
                // Body
                .child(
                    div()
                        .id("settings-body")
                        .flex()
                        .flex_col()
                        .flex_1()
                        .overflow_y_scroll()
                        .p(px(16.0))
                        .gap(px(16.0))
                        // Sync Animation Card
                        .child(section_card(
                            "Sync Animation",
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(12.0))
                                .child(setting_row(
                                    "Animation",
                                    div()
                                        .flex()
                                        .gap(px(6.0))
                                        .child(toggle_btn(
                                            "lyrics-anim-static",
                                            "Static",
                                            cfg.lyrics_anim == LyricsAnim::Static,
                                            cx.listener(|view, _, _, cx| {
                                                view.config.lyrics_anim = LyricsAnim::Static;
                                                view.falling_out_lines.clear();
                                                view.fallen_lines.clear();
                                                view.config.save();
                                                cx.notify();
                                            }),
                                        ))
                                        .child(toggle_btn(
                                            "lyrics-anim-sweep",
                                            "Sweep",
                                            cfg.lyrics_anim == LyricsAnim::Sweep,
                                            cx.listener(|view, _, _, cx| {
                                                view.config.lyrics_anim = LyricsAnim::Sweep;
                                                view.falling_out_lines.clear();
                                                view.fallen_lines.clear();
                                                view.config.save();
                                                cx.notify();
                                            }),
                                        ))
                                        .child(toggle_btn(
                                            "lyrics-anim-falling",
                                            "Falling",
                                            cfg.lyrics_anim == LyricsAnim::Falling,
                                            cx.listener(|view, _, _, cx| {
                                                view.config.lyrics_anim = LyricsAnim::Falling;
                                                view.falling_out_lines.clear();
                                                view.fallen_lines.clear();
                                                view.config.save();
                                                cx.notify();
                                            }),
                                        )),
                                ))
                                .child(setting_row(
                                    "Scroll Mode",
                                    div()
                                        .flex()
                                        .gap(px(6.0))
                                        .child(toggle_btn(
                                            "scroll-mode-center",
                                            "Center",
                                            cfg.lyrics_scroll_mode == LyricsScrollMode::Center,
                                            cx.listener(|view, _, _, cx| {
                                                view.config.lyrics_scroll_mode =
                                                    LyricsScrollMode::Center;
                                                view.config.save();
                                                cx.notify();
                                            }),
                                        ))
                                        .child(toggle_btn(
                                            "scroll-mode-free",
                                            "Free",
                                            cfg.lyrics_scroll_mode == LyricsScrollMode::Free,
                                            cx.listener(|view, _, _, cx| {
                                                view.config.lyrics_scroll_mode =
                                                    LyricsScrollMode::Free;
                                                view.config.save();
                                                cx.notify();
                                            }),
                                        )),
                                )),
                        ))
                        // Typography Card
                        .child(section_card(
                            "Typography & Scale",
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(12.0))
                                .child(stepper_row(
                                    "Lyrics Scale",
                                    format!("{:.0}%", cfg.lyrics_scale * 100.0),
                                    "scale",
                                    cx.listener(|view, _, _, cx| {
                                        view.config.lyrics_scale =
                                            (view.config.lyrics_scale - 0.1).clamp(0.6, 2.0);
                                        view.config.save();
                                        cx.notify();
                                    }),
                                    cx.listener(|view, _, _, cx| {
                                        view.config.lyrics_scale =
                                            (view.config.lyrics_scale + 0.1).clamp(0.6, 2.0);
                                        view.config.save();
                                        cx.notify();
                                    }),
                                    cx.listener(|view, _, _, cx| {
                                        view.config.lyrics_scale = 1.0;
                                        view.config.save();
                                        cx.notify();
                                    }),
                                ))
                                .child(stepper_row(
                                    "Highlight",
                                    format!("{:.0}%", cfg.lyrics_hl_scale * 100.0),
                                    "hl",
                                    cx.listener(|view, _, _, cx| {
                                        view.config.lyrics_hl_scale =
                                            (view.config.lyrics_hl_scale - 0.05).clamp(0.6, 1.8);
                                        view.config.save();
                                        cx.notify();
                                    }),
                                    cx.listener(|view, _, _, cx| {
                                        view.config.lyrics_hl_scale =
                                            (view.config.lyrics_hl_scale + 0.05).clamp(0.6, 1.8);
                                        view.config.save();
                                        cx.notify();
                                    }),
                                    cx.listener(|view, _, _, cx| {
                                        view.config.lyrics_hl_scale = 1.0;
                                        view.config.save();
                                        cx.notify();
                                    }),
                                ))
                                .child(stepper_row(
                                    "Non-highlight",
                                    format!("{:.0}%", cfg.lyrics_non_hl_scale * 100.0),
                                    "nonhl",
                                    cx.listener(|view, _, _, cx| {
                                        view.config.lyrics_non_hl_scale =
                                            (view.config.lyrics_non_hl_scale - 0.05)
                                                .clamp(0.4, 1.2);
                                        view.config.save();
                                        cx.notify();
                                    }),
                                    cx.listener(|view, _, _, cx| {
                                        view.config.lyrics_non_hl_scale =
                                            (view.config.lyrics_non_hl_scale + 0.05)
                                                .clamp(0.4, 1.2);
                                        view.config.save();
                                        cx.notify();
                                    }),
                                    cx.listener(|view, _, _, cx| {
                                        view.config.lyrics_non_hl_scale = 0.72;
                                        view.config.save();
                                        cx.notify();
                                    }),
                                )),
                        ))
                        // Playback & Sync Card
                        .child(section_card(
                            "Playback & Sync",
                            stepper_row(
                                "Audio Offset",
                                format!("{:+.1}s", cfg.lyrics_offset_secs),
                                "offset",
                                cx.listener(|view, _, _, cx| {
                                    view.config.lyrics_offset_secs =
                                        ((view.config.lyrics_offset_secs - 0.2) * 10.0).round()
                                            / 10.0;
                                    view.config.save();
                                    cx.notify();
                                }),
                                cx.listener(|view, _, _, cx| {
                                    view.config.lyrics_offset_secs =
                                        ((view.config.lyrics_offset_secs + 0.2) * 10.0).round()
                                            / 10.0;
                                    view.config.save();
                                    cx.notify();
                                }),
                                cx.listener(|view, _, _, cx| {
                                    view.config.lyrics_offset_secs = 0.0;
                                    view.config.save();
                                    cx.notify();
                                }),
                            ),
                        ))
                        // AI Word Sync (stable-ts) Card
                        .child(section_card(
                            "AI Word Sync (stable-ts)",
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(12.0))
                                .child(setting_row(
                                    "Auto Word Sync",
                                    div()
                                        .flex()
                                        .gap(px(6.0))
                                        .child(toggle_btn(
                                            "stable-ts-off",
                                            "Off",
                                            !cfg.stable_ts_enabled,
                                            cx.listener(|view, _, _, cx| {
                                                view.config.stable_ts_enabled = false;
                                                view.config.save();
                                                cx.notify();
                                            }),
                                        ))
                                        .child(toggle_btn(
                                            "stable-ts-on",
                                            "On",
                                            cfg.stable_ts_enabled,
                                            cx.listener(|view, _, _, cx| {
                                                view.config.stable_ts_enabled = true;
                                                view.config.save();
                                                cx.notify();
                                            }),
                                        )),
                                ))
                                .child(setting_row(
                                    "Model",
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .gap(px(4.0))
                                        .child(toggle_btn(
                                            "sts-model-tiny",
                                            "tiny",
                                            cfg.stable_ts_model == StableTsModel::Tiny,
                                            cx.listener(|view, _, _, cx| {
                                                view.config.stable_ts_model = StableTsModel::Tiny;
                                                view.config.save();
                                                cx.notify();
                                            }),
                                        ))
                                        .child(toggle_btn(
                                            "sts-model-base",
                                            "base",
                                            cfg.stable_ts_model == StableTsModel::Base,
                                            cx.listener(|view, _, _, cx| {
                                                view.config.stable_ts_model = StableTsModel::Base;
                                                view.config.save();
                                                cx.notify();
                                            }),
                                        ))
                                        .child(toggle_btn(
                                            "sts-model-small",
                                            "small",
                                            cfg.stable_ts_model == StableTsModel::Small,
                                            cx.listener(|view, _, _, cx| {
                                                view.config.stable_ts_model = StableTsModel::Small;
                                                view.config.save();
                                                cx.notify();
                                            }),
                                        ))
                                        .child(toggle_btn(
                                            "sts-model-medium",
                                            "medium",
                                            cfg.stable_ts_model == StableTsModel::Medium,
                                            cx.listener(|view, _, _, cx| {
                                                view.config.stable_ts_model = StableTsModel::Medium;
                                                view.config.save();
                                                cx.notify();
                                            }),
                                        ))
                                        .child(toggle_btn(
                                            "sts-model-turbo",
                                            "turbo",
                                            cfg.stable_ts_model == StableTsModel::LargeV3Turbo,
                                            cx.listener(|view, _, _, cx| {
                                                view.config.stable_ts_model =
                                                    StableTsModel::LargeV3Turbo;
                                                view.config.save();
                                                cx.notify();
                                            }),
                                        )),
                                ))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(theme::TEXT_MUTED))
                                                .truncate()
                                                .child(
                                                    view.stable_ts_status
                                                        .clone()
                                                        .unwrap_or_else(|| {
                                                            "Downloads model on first run"
                                                                .to_string()
                                                        }),
                                                ),
                                        )
                                        .child(
                                            Button::new("stable-ts-run-now")
                                                .primary()
                                                .small()
                                                .label(if view.stable_ts_running {
                                                    "Syncing..."
                                                } else {
                                                    "Sync Track"
                                                })
                                                .on_click(cx.listener(|view, _, _, cx| {
                                                    view.trigger_stable_ts_for_current(cx);
                                                })),
                                        ),
                                ),
                        ))
                        // Interface Card
                        .child(section_card(
                            "Interface",
                            setting_row(
                                "Background",
                                div()
                                    .flex()
                                    .gap(px(6.0))
                                    .child(toggle_btn(
                                        "bg-grid",
                                        "Signature Grid",
                                        cfg.bg_mode == BackgroundMode::SignatureGrid,
                                        cx.listener(|view, _, _, cx| {
                                            view.config.bg_mode = BackgroundMode::SignatureGrid;
                                            view.config.save();
                                            cx.notify();
                                        }),
                                    ))
                                    .child(toggle_btn(
                                        "bg-drip",
                                        "Oil Paint Drip",
                                        cfg.bg_mode == BackgroundMode::OilPaintDrip,
                                        cx.listener(|view, _, _, cx| {
                                            view.config.bg_mode = BackgroundMode::OilPaintDrip;
                                            view.config.save();
                                            cx.notify();
                                        }),
                                    )),
                            ),
                        )),
                ),
        )
}

fn section_card(title: &str, content: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT_SECONDARY))
                .child(title.to_string()),
        )
        .child(
            div()
                .p(px(14.0))
                .rounded(px(theme::RADIUS_CARD))
                .bg(rgba(0xffffff08))
                .border_1()
                .border_color(rgb(theme::BORDER_DARK))
                .child(content),
        )
}

fn setting_row(label: &str, control: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .text_xs()
                .text_color(rgb(theme::TEXT_PRIMARY))
                .child(label.to_string()),
        )
        .child(control)
}

fn toggle_btn(
    id: &'static str,
    label: &'static str,
    active: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let mut btn = Button::new(id).small().label(label).on_click(on_click);
    if active {
        btn = btn.primary();
    } else {
        btn = btn.outline();
    }
    btn
}

fn stepper_row(
    label: &str,
    value: String,
    id_prefix: &str,
    on_minus: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_plus: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_reset: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    setting_row(
        label,
        div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(
                Button::new(SharedString::from(format!("{}-minus", id_prefix)))
                    .outline()
                    .small()
                    .label("−")
                    .on_click(on_minus),
            )
            .child(
                div()
                    .w(px(46.0))
                    .text_center()
                    .text_xs()
                    .text_color(rgb(theme::TEXT_PRIMARY))
                    .child(value),
            )
            .child(
                Button::new(SharedString::from(format!("{}-plus", id_prefix)))
                    .outline()
                    .small()
                    .label("+")
                    .on_click(on_plus),
            )
            .child(
                Button::new(SharedString::from(format!("{}-reset", id_prefix)))
                    .ghost()
                    .small()
                    .label("Reset")
                    .on_click(on_reset),
            ),
    )
}
