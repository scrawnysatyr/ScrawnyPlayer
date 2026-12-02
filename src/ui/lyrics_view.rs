use crate::ui::{find_active_line, PlayerState};
use dioxus::prelude::*;

#[component]
pub fn LyricsView(mut state: Signal<PlayerState>) -> Element {
    let s = state.read();
    let track = s.current_track.clone();
    let lyrics = s.current_lyrics.clone();
    let pos = s.position_secs;
    let ambient = s.ambient_color;
    let cover = track
        .as_ref()
        .and_then(|t| s.cover_data_uris.get(&t.path).cloned());
    drop(s);

    let active_idx = if lyrics.is_synced {
        find_active_line(&lyrics.lines, pos)
    } else {
        None
    };

    let r = (ambient >> 16) & 0xff;
    let g = (ambient >> 8) & 0xff;
    let b = ambient & 0xff;
    let tint = format!("background: radial-gradient(circle at 25% 40%, rgba({r},{g},{b},0.38), transparent 70%);");

    rsx! {
        section { class: "lyrics-overlay", style: "{tint}",
            div { class: "lyrics-header",
                span { class: "brand-title", "Synced Lyrics" }
                button {
                    class: "btn-ghost",
                    onclick: move |_| state.write().fullscreen_lyrics = false,
                    "Close"
                }
            }
            div { class: "lyrics-body",
                div { class: "lyrics-art-col",
                    if let Some(uri) = cover {
                        img { class: "lyrics-art", src: "{uri}" }
                    } else {
                        div { class: "lyrics-art", "♪" }
                    }
                    if let Some(tr) = track {
                        div { class: "track-title", style: "font-size: 18px; text-align: center;", "{tr.title}" }
                        div { class: "track-sub", style: "font-size: 13px; text-align: center;", "{tr.artist} — {tr.album}" }
                    }
                }
                div { class: "lyrics-lines",
                    if lyrics.lines.is_empty() {
                        div { class: "empty-state", "No lyrics found for this track." }
                    } else {
                        for (idx, line) in lyrics.lines.iter().enumerate() {
                            {
                                let is_active = active_idx == Some(idx);
                                let start = line.start_secs;
                                let cls = if is_active { "lyric-line active" } else { "lyric-line" };
                                rsx! {
                                    div {
                                        class: "{cls}",
                                        onclick: move |_| {
                                            if lyrics.is_synced {
                                                state.write().seek(start);
                                            }
                                        },
                                        if lyrics.has_word_sync && !line.words.is_empty() {
                                            for word in &line.words {
                                                {
                                                    let w_active = pos >= word.start_secs && pos <= word.end_secs;
                                                    let w_cls = if w_active { "lyric-word active" } else { "lyric-word" };
                                                    rsx! {
                                                        span { class: "{w_cls}", "{word.text} " }
                                                    }
                                                }
                                            }
                                        } else {
                                            "{line.text}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
