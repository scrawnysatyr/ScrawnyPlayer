use crate::ui::{format_time, PlayerState};
use dioxus::prelude::*;

#[component]
pub fn BottomBar(mut state: Signal<PlayerState>) -> Element {
    let s = state.read();
    let current = s.current_track.clone();
    let is_playing = s.is_playing;
    let pos = s.position_secs;
    let dur = current.as_ref().map(|t| t.duration_secs.max(1.0)).unwrap_or(1.0);
    let volume = s.config.volume;
    let show_lyrics = s.fullscreen_lyrics;
    let cover = current
        .as_ref()
        .and_then(|t| s.cover_data_uris.get(&t.path).cloned());
    drop(s);

    let pos_str = format_time(pos);
    let dur_str = format_time(dur);
    let vol_pct = (volume * 100.0).round() as u32;

    rsx! {
        footer { class: "bottom-bar",
            div { class: "now-playing",
                if let Some(uri) = cover {
                    img { class: "cover-thumb", src: "{uri}" }
                } else {
                    div { class: "cover-thumb", "♪" }
                }
                div { class: "track-meta",
                    if let Some(tr) = current {
                        div { class: "track-title", "{tr.title}" }
                        div { class: "track-sub", "{tr.artist}" }
                    } else {
                        div { class: "track-title", "Nothing playing" }
                        div { class: "track-sub", "Select a track" }
                    }
                }
            }

            div { class: "controls-center",
                div { class: "transport-btns",
                    button {
                        class: "btn-ghost",
                        onclick: move |_| state.write().play_prev(),
                        "⏮"
                    }
                    button {
                        class: "play-btn",
                        onclick: move |_| state.write().toggle_pause(),
                        if is_playing { "⏸" } else { "▶" }
                    }
                    button {
                        class: "btn-ghost",
                        onclick: move |_| state.write().play_next(),
                        "⏭"
                    }
                }
                div { class: "seek-row",
                    span { "{pos_str}" }
                    input {
                        class: "range-slider",
                        r#type: "range",
                        min: "0",
                        max: "{dur}",
                        step: "0.5",
                        value: "{pos}",
                        oninput: move |evt| {
                            if let Ok(v) = evt.value().parse::<f32>() {
                                state.write().seek(v);
                            }
                        }
                    }
                    span { "{dur_str}" }
                }
            }

            div { class: "right-controls",
                button {
                    class: if show_lyrics { "btn-ghost active" } else { "btn-ghost" },
                    onclick: move |_| {
                        let mut st = state.write();
                        st.fullscreen_lyrics = !st.fullscreen_lyrics;
                    },
                    "Lyrics"
                }
                input {
                    class: "range-slider",
                    style: "max-width: 90px;",
                    r#type: "range",
                    min: "0",
                    max: "100",
                    value: "{vol_pct}",
                    oninput: move |evt| {
                        if let Ok(v) = evt.value().parse::<f32>() {
                            state.write().set_volume(v / 100.0);
                        }
                    }
                }
            }
        }
    }
}
