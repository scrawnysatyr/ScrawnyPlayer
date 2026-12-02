use crate::model::{RightTab, Track, ViewMode};
use crate::ui::theme;
use crate::ui::{ScrawnyPlayerView, format_time};
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::collections::BTreeMap;

pub fn render(view: &ScrawnyPlayerView, cx: &mut Context<ScrawnyPlayerView>) -> impl IntoElement {
    let tabs = [
        (RightTab::List, "List".to_string()),
        (RightTab::Artist, "Artist".to_string()),
        (RightTab::Album, "Album".to_string()),
        (
            RightTab::Queue,
            if view.manual_queue.is_empty() {
                "Queue".to_string()
            } else {
                format!("Queue ({})", view.manual_queue.len())
            },
        ),
    ];

    let tab_bar = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .pb(px(10.0))
        .border_b_1()
        .border_color(rgb(theme::BORDER_DARK))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .children(tabs.into_iter().map(|(tab, label)| {
                    let active = view.right_tab == tab;
                    let id = SharedString::from(format!("tab-{:?}", tab));
                    div()
                        .id(id)
                        .px(px(12.0))
                        .py(px(5.0))
                        .rounded(px(theme::RADIUS_CONTROL))
                        .cursor_pointer()
                        .bg(if active {
                            rgb(theme::ACCENT_ORANGE)
                        } else {
                            rgb(theme::ELEVATED_DARK)
                        })
                        .border_1()
                        .border_color(if active {
                            rgb(theme::ACCENT_ORANGE_BRIGHT)
                        } else {
                            rgb(theme::BORDER_DARK)
                        })
                        .hover(|s| {
                            if active {
                                s
                            } else {
                                s.bg(rgb(theme::HOVER_DARK))
                                    .border_color(rgb(theme::ACCENT_ORANGE))
                            }
                        })
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(theme::TEXT_PRIMARY))
                        .child(label)
                        .on_click(cx.listener(move |view, _ev, _window, cx| {
                            view.right_tab = tab;
                            if tab != RightTab::Artist {
                                view.selected_artist = None;
                            }
                            if tab != RightTab::Album {
                                view.selected_album = None;
                            }
                            cx.notify();
                        }))
                })),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(view_mode_btn(
                    "List",
                    "icons/list-ul.svg",
                    ViewMode::List,
                    view.view_mode == ViewMode::List,
                    cx,
                ))
                .child(view_mode_btn(
                    "Cards",
                    "icons/grid-fill.svg",
                    ViewMode::Cards,
                    view.view_mode == ViewMode::Cards,
                    cx,
                )),
        );

    let body: AnyElement = match view.right_tab {
        RightTab::List => render_track_collection(
            view,
            &view.tracks,
            "No songs in the selected folder.",
            cx,
        ),
        RightTab::Artist => {
            if let Some(artist) = &view.selected_artist {
                let filtered: Vec<Track> = view
                    .tracks
                    .iter()
                    .filter(|t| &t.artist == artist)
                    .cloned()
                    .collect();
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .id("back-artists")
                                    .px(px(10.0))
                                    .py(px(4.0))
                                    .rounded(px(theme::RADIUS_CONTROL))
                                    .bg(rgb(theme::ELEVATED_DARK))
                                    .border_1()
                                    .border_color(rgb(theme::BORDER_DARK))
                                    .hover(|s| s.border_color(rgb(theme::ACCENT_ORANGE)))
                                    .cursor_pointer()
                                    .text_xs()
                                    .child("← Artists")
                                    .on_click(cx.listener(|view, _ev, _window, cx| {
                                        view.selected_artist = None;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(artist.clone()),
                            ),
                    )
                    .child(render_track_collection(
                        view,
                        &filtered,
                        "No songs for this artist.",
                        cx,
                    ))
                    .into_any_element()
            } else {
                render_artists_view(view, cx)
            }
        }
        RightTab::Album => {
            if let Some(album) = &view.selected_album {
                let filtered: Vec<Track> = view
                    .tracks
                    .iter()
                    .filter(|t| &t.album == album)
                    .cloned()
                    .collect();
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .id("back-albums")
                                    .px(px(10.0))
                                    .py(px(4.0))
                                    .rounded(px(theme::RADIUS_CONTROL))
                                    .bg(rgb(theme::ELEVATED_DARK))
                                    .border_1()
                                    .border_color(rgb(theme::BORDER_DARK))
                                    .hover(|s| s.border_color(rgb(theme::ACCENT_ORANGE)))
                                    .cursor_pointer()
                                    .text_xs()
                                    .child("← Albums")
                                    .on_click(cx.listener(|view, _ev, _window, cx| {
                                        view.selected_album = None;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(album.clone()),
                            ),
                    )
                    .child(render_track_collection(
                        view,
                        &filtered,
                        "No songs in this album.",
                        cx,
                    ))
                    .into_any_element()
            } else {
                render_albums_view(view, cx)
            }
        }
        RightTab::Queue => render_queue_view(view, cx),
    };

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .h_full()
        .bg(rgb(theme::BG_BLACK))
        .p(px(14.0))
        .gap(px(12.0))
        .child(tab_bar)
        .when_some(view.status_error.clone(), |this, err| {
            this.child(
                div()
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(theme::RADIUS_CONTROL))
                    .bg(rgb(0x3a1414))
                    .text_xs()
                    .text_color(rgb(0xff9999))
                    .child(err),
            )
        })
        .child(body)
}

fn view_mode_btn(
    label: &'static str,
    icon_path: &'static str,
    mode: ViewMode,
    active: bool,
    cx: &mut Context<ScrawnyPlayerView>,
) -> impl IntoElement {
    let id = SharedString::from(format!("mode-{:?}", mode));
    let icon_color = if active {
        rgb(theme::ACCENT_ORANGE_BRIGHT)
    } else {
        rgb(theme::TEXT_SECONDARY)
    };
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(5.0))
        .px(px(10.0))
        .py(px(5.0))
        .rounded(px(theme::RADIUS_CONTROL))
        .cursor_pointer()
        .bg(if active {
            rgb(theme::ACTIVE_TINT)
        } else {
            rgb(theme::ELEVATED_DARK)
        })
        .border_1()
        .border_color(if active {
            rgb(theme::ACCENT_ORANGE)
        } else {
            rgb(theme::BORDER_DARK)
        })
        .text_xs()
        .text_color(icon_color)
        .child(svg().path(icon_path).size(px(12.0)).text_color(icon_color))
        .child(label)
        .on_click(cx.listener(move |view, _ev, _window, cx| {
            view.view_mode = mode;
            cx.notify();
        }))
}

fn render_track_collection(
    view: &ScrawnyPlayerView,
    tracks: &[Track],
    empty_msg: &'static str,
    cx: &mut Context<ScrawnyPlayerView>,
) -> AnyElement {
    if tracks.is_empty() {
        return div()
            .pt(px(20.0))
            .text_sm()
            .text_color(rgb(theme::TEXT_MUTED))
            .child(empty_msg)
            .into_any_element();
    }

    let current_path = view.current_track.as_ref().map(|t| t.path.clone());

    match view.view_mode {
        ViewMode::List => {
            let items: Vec<AnyElement> = tracks
                .iter()
                .enumerate()
                .map(|(i, track)| {
                    let is_current = current_path.as_ref() == Some(&track.path);
                    let t_play = track.clone();
                    let t_queue = track.clone();
                    div()
                        .id(SharedString::from(format!("track-row-{}", i)))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px(px(10.0))
                        .py(px(7.0))
                        .rounded(px(theme::RADIUS_CONTROL))
                        .bg(if is_current {
                            rgb(theme::ACTIVE_TINT)
                        } else {
                            rgb(theme::ELEVATED_DARK)
                        })
                        .border_1()
                        .border_color(if is_current {
                            rgb(theme::ACCENT_ORANGE)
                        } else {
                            rgb(theme::BORDER_DARK)
                        })
                        .hover(|s| {
                            if is_current {
                                s
                            } else {
                                s.bg(rgb(theme::HOVER_DARK))
                                    .border_color(rgb(theme::ACCENT_ORANGE))
                            }
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(move |view, _ev, _window, cx| {
                            view.play_track(t_play.clone());
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(10.0))
                                .min_w_0()
                                .flex_1()
                                .child(render_cover(view, track, 38.0, theme::RADIUS_CONTROL))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .min_w_0()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(if is_current {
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
                                                    "{} • {}",
                                                    track.artist, track.album
                                                )),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme::TEXT_MUTED))
                                        .child(format_time(track.duration_secs)),
                                )
                                .child(
                                    div()
                                        .id(SharedString::from(format!("q-btn-{}", i)))
                                        .px(px(8.0))
                                        .py(px(4.0))
                                        .rounded(px(theme::RADIUS_CONTROL))
                                        .bg(rgb(theme::SURFACE_DARK))
                                        .border_1()
                                        .border_color(rgb(theme::BORDER_DARK))
                                        .hover(|s| {
                                            s.bg(rgb(theme::ACCENT_ORANGE))
                                                .border_color(rgb(theme::ACCENT_ORANGE_BRIGHT))
                                        })
                                        .text_xs()
                                        .child("+ Queue")
                                        .on_click(cx.listener(move |view, _ev, _window, cx| {
                                            cx.stop_propagation();
                                            view.enqueue_manual(t_queue.clone());
                                            cx.notify();
                                        })),
                                ),
                        )
                        .into_any_element()
                })
                .collect();

            div()
                .id("track-list-scroll")
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .gap(px(6.0))
                .children(items)
                .into_any_element()
        }
        ViewMode::Cards => {
            let cards: Vec<AnyElement> = tracks
                .iter()
                .enumerate()
                .map(|(i, track)| {
                    let is_current = current_path.as_ref() == Some(&track.path);
                    let t_play = track.clone();
                    let t_queue = track.clone();
                    div()
                        .id(SharedString::from(format!("track-card-{}", i)))
                        .flex()
                        .flex_col()
                        .w(px(172.0))
                        .p(px(10.0))
                        .gap(px(6.0))
                        .rounded(px(theme::RADIUS_CARD))
                        .bg(if is_current {
                            rgb(theme::ACTIVE_TINT)
                        } else {
                            rgb(theme::ELEVATED_DARK)
                        })
                        .border_1()
                        .border_color(if is_current {
                            rgb(theme::ACCENT_ORANGE)
                        } else {
                            rgb(theme::BORDER_DARK)
                        })
                        .hover(|s| {
                            if is_current {
                                s
                            } else {
                                s.bg(rgb(theme::HOVER_DARK))
                                    .border_color(rgb(theme::ACCENT_ORANGE))
                            }
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(move |view, _ev, _window, cx| {
                            view.play_track(t_play.clone());
                            cx.notify();
                        }))
                        .child(render_cover(view, track, 150.0, theme::RADIUS_CONTROL))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(if is_current {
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
                                .child(track.artist.clone()),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .pt(px(2.0))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme::TEXT_MUTED))
                                        .child(format_time(track.duration_secs)),
                                )
                                .child(
                                    div()
                                        .id(SharedString::from(format!("card-q-{}", i)))
                                        .px(px(8.0))
                                        .py(px(3.0))
                                        .rounded(px(theme::RADIUS_CONTROL))
                                        .bg(rgb(theme::SURFACE_DARK))
                                        .border_1()
                                        .border_color(rgb(theme::BORDER_DARK))
                                        .hover(|s| s.bg(rgb(theme::ACCENT_ORANGE)))
                                        .text_xs()
                                        .child("+ Queue")
                                        .on_click(cx.listener(move |view, _ev, _window, cx| {
                                            cx.stop_propagation();
                                            view.enqueue_manual(t_queue.clone());
                                            cx.notify();
                                        })),
                                ),
                        )
                        .into_any_element()
                })
                .collect();

            div()
                .id("track-cards-scroll")
                .flex()
                .flex_row()
                .flex_wrap()
                .content_start()
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .gap(px(10.0))
                .children(cards)
                .into_any_element()
        }
    }
}

fn render_artists_view(
    view: &ScrawnyPlayerView,
    cx: &mut Context<ScrawnyPlayerView>,
) -> AnyElement {
    let mut grouped: BTreeMap<String, usize> = BTreeMap::new();
    for t in &view.tracks {
        *grouped.entry(t.artist.clone()).or_insert(0) += 1;
    }

    if grouped.is_empty() {
        return div()
            .pt(px(20.0))
            .text_sm()
            .text_color(rgb(theme::TEXT_MUTED))
            .child("No artists found.")
            .into_any_element();
    }

    let rows: Vec<AnyElement> = grouped
        .into_iter()
        .enumerate()
        .map(|(i, (artist, count))| {
            let a_click = artist.clone();
            div()
                .id(SharedString::from(format!("artist-row-{}", i)))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(12.0))
                .py(px(9.0))
                .rounded(px(theme::RADIUS_CONTROL))
                .bg(rgb(theme::ELEVATED_DARK))
                .border_1()
                .border_color(rgb(theme::BORDER_DARK))
                .hover(|s| {
                    s.bg(rgb(theme::HOVER_DARK))
                        .border_color(rgb(theme::ACCENT_ORANGE))
                })
                .cursor_pointer()
                .on_click(cx.listener(move |view, _ev, _window, cx| {
                    view.selected_artist = Some(a_click.clone());
                    cx.notify();
                }))
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .child(artist),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child(format!("{count} songs")),
                )
                .into_any_element()
        })
        .collect();

    div()
        .id("artists-scroll")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .gap(px(6.0))
        .children(rows)
        .into_any_element()
}

fn render_albums_view(
    view: &ScrawnyPlayerView,
    cx: &mut Context<ScrawnyPlayerView>,
) -> AnyElement {
    let mut grouped: BTreeMap<String, (Track, usize)> = BTreeMap::new();
    for t in &view.tracks {
        grouped
            .entry(t.album.clone())
            .and_modify(|(_, c)| *c += 1)
            .or_insert_with(|| (t.clone(), 1));
    }

    if grouped.is_empty() {
        return div()
            .pt(px(20.0))
            .text_sm()
            .text_color(rgb(theme::TEXT_MUTED))
            .child("No albums found.")
            .into_any_element();
    }

    let rows: Vec<AnyElement> = grouped
        .into_iter()
        .enumerate()
        .map(|(i, (album, (sample, count)))| {
            let a_click = album.clone();
            div()
                .id(SharedString::from(format!("album-row-{}", i)))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(12.0))
                .py(px(8.0))
                .rounded(px(theme::RADIUS_CONTROL))
                .bg(rgb(theme::ELEVATED_DARK))
                .border_1()
                .border_color(rgb(theme::BORDER_DARK))
                .hover(|s| {
                    s.bg(rgb(theme::HOVER_DARK))
                        .border_color(rgb(theme::ACCENT_ORANGE))
                })
                .cursor_pointer()
                .on_click(cx.listener(move |view, _ev, _window, cx| {
                    view.selected_album = Some(a_click.clone());
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .child(render_cover(view, &sample, 40.0, theme::RADIUS_CONTROL))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(album),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme::TEXT_MUTED))
                                        .child(format!("{} • {count} songs", sample.artist)),
                                ),
                        ),
                )
                .into_any_element()
        })
        .collect();

    div()
        .id("albums-scroll")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .gap(px(6.0))
        .children(rows)
        .into_any_element()
}

fn render_queue_view(
    view: &ScrawnyPlayerView,
    cx: &mut Context<ScrawnyPlayerView>,
) -> AnyElement {
    let header = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_xs()
                .text_color(rgb(theme::TEXT_MUTED))
                .child("Manual Queue (only manually added songs)"),
        )
        .when(!view.manual_queue.is_empty(), |this| {
            this.child(
                div()
                    .id("clear-queue-btn")
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(px(theme::RADIUS_CONTROL))
                    .bg(rgb(theme::ELEVATED_DARK))
                    .border_1()
                    .border_color(rgb(theme::BORDER_DARK))
                    .hover(|s| s.border_color(rgb(theme::ACCENT_ORANGE)))
                    .cursor_pointer()
                    .text_xs()
                    .child("Clear Queue")
                    .on_click(cx.listener(|view, _ev, _window, cx| {
                        view.manual_queue.clear();
                        cx.notify();
                    })),
            )
        });

    if view.manual_queue.is_empty() {
        return div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(header)
            .child(
                div()
                    .pt(px(12.0))
                    .text_sm()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("Queue is empty. Click '+ Queue' on any song."),
            )
            .into_any_element();
    }

    let rows: Vec<AnyElement> = view
        .manual_queue
        .iter()
        .enumerate()
        .map(|(idx, track)| {
            div()
                .id(SharedString::from(format!("queue-row-{}", idx)))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(10.0))
                .py(px(6.0))
                .rounded(px(theme::RADIUS_CONTROL))
                .bg(rgb(theme::ELEVATED_DARK))
                .border_1()
                .border_color(rgb(theme::BORDER_DARK))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme::TEXT_MUTED))
                                .child(format!("{}.", idx + 1)),
                        )
                        .child(render_cover(view, track, 34.0, theme::RADIUS_CONTROL))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(track.title.clone()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(theme::TEXT_MUTED))
                                        .child(track.artist.clone()),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .id(SharedString::from(format!("q-play-{}", idx)))
                                .px(px(8.0))
                                .py(px(4.0))
                                .rounded(px(theme::RADIUS_CONTROL))
                                .bg(rgb(theme::SURFACE_DARK))
                                .border_1()
                                .border_color(rgb(theme::BORDER_DARK))
                                .hover(|s| s.bg(rgb(theme::ACCENT_ORANGE)))
                                .cursor_pointer()
                                .text_xs()
                                .child("▶")
                                .on_click(cx.listener(move |view, _ev, _window, cx| {
                                    if idx < view.manual_queue.len() {
                                        let track = view.manual_queue.remove(idx);
                                        view.play_track(track);
                                        cx.notify();
                                    }
                                })),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("q-rm-{}", idx)))
                                .px(px(8.0))
                                .py(px(4.0))
                                .rounded(px(theme::RADIUS_CONTROL))
                                .bg(rgb(theme::SURFACE_DARK))
                                .border_1()
                                .border_color(rgb(theme::BORDER_DARK))
                                .hover(|s| s.border_color(rgb(theme::ACCENT_ORANGE)))
                                .cursor_pointer()
                                .text_xs()
                                .child("Remove")
                                .on_click(cx.listener(move |view, _ev, _window, cx| {
                                    if idx < view.manual_queue.len() {
                                        view.manual_queue.remove(idx);
                                        cx.notify();
                                    }
                                })),
                        ),
                )
                .into_any_element()
        })
        .collect();

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap(px(10.0))
        .child(header)
        .child(
            div()
                .id("queue-scroll")
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .gap(px(6.0))
                .children(rows),
        )
        .into_any_element()
}

pub fn render_cover(
    view: &ScrawnyPlayerView,
    track: &Track,
    size_px: f32,
    radius: f32,
) -> AnyElement {
    if let Some(render_img) = view.cover_images.get(&track.path) {
        img(render_img.clone())
            .w(px(size_px))
            .h(px(size_px))
            .rounded(px(radius))
            .object_fit(ObjectFit::Cover)
            .into_any_element()
    } else {
        div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(size_px))
            .h(px(size_px))
            .rounded(px(radius))
            .bg(rgb(theme::ELEVATED_DARK))
            .border_1()
            .border_color(rgb(theme::BORDER_DARK))
            .text_color(rgb(theme::ACCENT_ORANGE))
            .text_size(px((size_px * 0.42).clamp(12.0, 36.0)))
            .child("♪")
            .into_any_element()
    }
}
