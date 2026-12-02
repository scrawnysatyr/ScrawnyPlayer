use crate::model::{RightTab, Track, ViewMode};
use crate::ui::{format_time, PlayerState};
use dioxus::prelude::*;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

#[component]
pub fn LibraryView(mut state: Signal<PlayerState>) -> Element {
    let s = state.read();
    let right_tab = s.right_tab;
    let view_mode = s.view_mode;
    let tracks = s.tracks.clone();
    let manual_queue = s.manual_queue.clone();
    let current_path = s.current_track.as_ref().map(|t| t.path.clone());
    let selected_artist = s.selected_artist.clone();
    let selected_album = s.selected_album.clone();
    let covers = s.cover_data_uris.clone();
    drop(s);

    rsx! {
        main { class: "main-panel",
            div { class: "toolbar",
                div { class: "tabs",
                    TabButton { state, tab: RightTab::List, label: "List", active: right_tab == RightTab::List }
                    TabButton { state, tab: RightTab::Artist, label: "Artist", active: right_tab == RightTab::Artist }
                    TabButton { state, tab: RightTab::Album, label: "Album", active: right_tab == RightTab::Album }
                    TabButton { state, tab: RightTab::Queue, label: format!("Queue ({})", manual_queue.len()), active: right_tab == RightTab::Queue }
                }
                div { class: "view-toggle",
                    button {
                        class: if view_mode == ViewMode::List { "btn-ghost active" } else { "btn-ghost" },
                        onclick: move |_| state.write().view_mode = ViewMode::List,
                        "List"
                    }
                    button {
                        class: if view_mode == ViewMode::Cards { "btn-ghost active" } else { "btn-ghost" },
                        onclick: move |_| state.write().view_mode = ViewMode::Cards,
                        "Cards"
                    }
                }
            }

            div { class: "content-scroll",
                match right_tab {
                    RightTab::List => rsx! {
                        TrackCollection { state, tracks, view_mode, current_path, covers }
                    },
                    RightTab::Queue => rsx! {
                        if manual_queue.is_empty() {
                            div { class: "empty-state", "Queue is empty. Click '+ Queue' on any track." }
                        } else {
                            div { class: "track-list",
                                for (idx, tr) in manual_queue.iter().enumerate() {
                                    div { class: "track-row",
                                        span { class: "track-dur", "{idx + 1}" }
                                        div { class: "track-meta",
                                            div { class: "track-title", "{tr.title}" }
                                            div { class: "track-sub", "{tr.artist} — {tr.album}" }
                                        }
                                        button {
                                            class: "btn-ghost",
                                            onclick: move |_| {
                                                state.write().manual_queue.remove(idx);
                                            },
                                            "Remove"
                                        }
                                    }
                                }
                            }
                        }
                    },
                    RightTab::Artist => rsx! {
                        if let Some(artist) = selected_artist {
                            div { style: "margin-bottom: 12px; display: flex; align-items: center; gap: 10px;",
                                button {
                                    class: "btn-ghost",
                                    onclick: move |_| state.write().selected_artist = None,
                                    "← All Artists"
                                }
                                span { style: "font-weight: 700;", "{artist}" }
                            }
                            TrackCollection {
                                state,
                                tracks: tracks.into_iter().filter(|t| t.artist == artist).collect(),
                                view_mode,
                                current_path,
                                covers,
                            }
                        } else {
                            ArtistList { state, tracks }
                        }
                    },
                    RightTab::Album => rsx! {
                        if let Some(album) = selected_album {
                            div { style: "margin-bottom: 12px; display: flex; align-items: center; gap: 10px;",
                                button {
                                    class: "btn-ghost",
                                    onclick: move |_| state.write().selected_album = None,
                                    "← All Albums"
                                }
                                span { style: "font-weight: 700;", "{album}" }
                            }
                            TrackCollection {
                                state,
                                tracks: tracks.into_iter().filter(|t| t.album == album).collect(),
                                view_mode,
                                current_path,
                                covers,
                            }
                        } else {
                            AlbumList { state, tracks }
                        }
                    },
                }
            }
        }
    }
}

#[component]
fn TabButton(mut state: Signal<PlayerState>, tab: RightTab, label: String, active: bool) -> Element {
    rsx! {
        button {
            class: if active { "tab-btn active" } else { "tab-btn" },
            onclick: move |_| {
                let mut s = state.write();
                s.right_tab = tab;
                s.selected_artist = None;
                s.selected_album = None;
            },
            "{label}"
        }
    }
}

#[component]
fn TrackCollection(
    mut state: Signal<PlayerState>,
    tracks: Vec<Track>,
    view_mode: ViewMode,
    current_path: Option<PathBuf>,
    covers: HashMap<PathBuf, String>,
) -> Element {
    if tracks.is_empty() {
        return rsx! {
            div { class: "empty-state", "No audio files in this folder." }
        };
    }

    if view_mode == ViewMode::Cards {
        rsx! {
            div { class: "cards-grid",
                for tr in tracks {
                    {
                        let is_playing = current_path.as_ref() == Some(&tr.path);
                        let cover = covers.get(&tr.path).cloned();
                        let tr_play = tr.clone();
                        let tr_queue = tr.clone();
                        rsx! {
                            div {
                                class: if is_playing { "track-card playing" } else { "track-card" },
                                onclick: move |_| state.write().play_track(tr_play.clone()),
                                if let Some(uri) = cover {
                                    img { class: "card-cover", src: "{uri}" }
                                } else {
                                    div { class: "card-cover", "♪" }
                                }
                                div { class: "track-title", "{tr.title}" }
                                div { class: "track-sub", "{tr.artist}" }
                                button {
                                    class: "btn-ghost",
                                    onclick: move |evt| {
                                        evt.stop_propagation();
                                        state.write().enqueue_manual(tr_queue.clone());
                                    },
                                    "+ Queue"
                                }
                            }
                        }
                    }
                }
            }
        }
    } else {
        rsx! {
            div { class: "track-list",
                for tr in tracks {
                    {
                        let is_playing = current_path.as_ref() == Some(&tr.path);
                        let cover = covers.get(&tr.path).cloned();
                        let tr_play = tr.clone();
                        let tr_queue = tr.clone();
                        let dur = format_time(tr.duration_secs);
                        rsx! {
                            div {
                                class: if is_playing { "track-row playing" } else { "track-row" },
                                onclick: move |_| state.write().play_track(tr_play.clone()),
                                if let Some(uri) = cover {
                                    img { class: "cover-thumb", src: "{uri}" }
                                } else {
                                    div { class: "cover-thumb", "♪" }
                                }
                                div { class: "track-meta",
                                    div { class: "track-title", "{tr.title}" }
                                    div { class: "track-sub", "{tr.artist} — {tr.album}" }
                                }
                                span { class: "track-dur", "{dur}" }
                                button {
                                    class: "btn-ghost",
                                    onclick: move |evt| {
                                        evt.stop_propagation();
                                        state.write().enqueue_manual(tr_queue.clone());
                                    },
                                    "+ Queue"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ArtistList(mut state: Signal<PlayerState>, tracks: Vec<Track>) -> Element {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for t in &tracks {
        *counts.entry(t.artist.clone()).or_insert(0) += 1;
    }
    if counts.is_empty() {
        return rsx! { div { class: "empty-state", "No artists found." } };
    }
    rsx! {
        div { class: "track-list",
            for (artist, count) in counts {
                {
                    let artist_click = artist.clone();
                    rsx! {
                        div {
                            class: "track-row",
                            onclick: move |_| state.write().selected_artist = Some(artist_click.clone()),
                            div { class: "track-meta",
                                div { class: "track-title", "{artist}" }
                                div { class: "track-sub", "{count} tracks" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn AlbumList(mut state: Signal<PlayerState>, tracks: Vec<Track>) -> Element {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for t in &tracks {
        *counts.entry(t.album.clone()).or_insert(0) += 1;
    }
    if counts.is_empty() {
        return rsx! { div { class: "empty-state", "No albums found." } };
    }
    rsx! {
        div { class: "track-list",
            for (album, count) in counts {
                {
                    let album_click = album.clone();
                    rsx! {
                        div {
                            class: "track-row",
                            onclick: move |_| state.write().selected_album = Some(album_click.clone()),
                            div { class: "track-meta",
                                div { class: "track-title", "{album}" }
                                div { class: "track-sub", "{count} tracks" }
                            }
                        }
                    }
                }
            }
        }
    }
}
