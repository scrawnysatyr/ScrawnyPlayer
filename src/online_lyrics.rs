use crate::model::{LyricLine, LyricWord, Lyrics};
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[derive(Clone, Debug)]
pub struct OnlineLyricCandidate {
    pub id: String,
    pub source: String,
    pub title: String,
    pub artist: String,
    pub duration_secs: f32,
    pub lyrics: Lyrics,
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn http_get_json(url: &str) -> Option<serde_json::Value> {
    let mut cmd = Command::new("curl.exe");
    cmd.args(["-s", "-L", "--max-time", "8", "-A", "ScrawnyPlayer/1.0", url]);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);
    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }
    serde_json::from_slice(&output.stdout).ok()
}

pub fn parse_yrc(src: &str) -> Lyrics {
    let mut lines: Vec<LyricLine> = Vec::new();
    for raw in src.lines() {
        let raw = raw.trim();
        if !raw.starts_with('[') {
            continue;
        }
        let Some(close_bracket) = raw.find(']') else {
            continue;
        };
        let header = &raw[1..close_bracket];
        let mut parts = header.split(',');
        let (Some(start_ms), Some(dur_ms)) = (
            parts.next().and_then(|s| s.parse::<f32>().ok()),
            parts.next().and_then(|s| s.parse::<f32>().ok()),
        ) else {
            continue;
        };

        let body = &raw[close_bracket + 1..];
        let mut words: Vec<LyricWord> = Vec::new();
        let mut rest = body;
        while let Some(open) = rest.find('(') {
            let Some(close) = rest[open..].find(')') else {
                break;
            };
            let close_abs = open + close;
            let meta = &rest[open + 1..close_abs];
            let after = &rest[close_abs + 1..];
            let next_open = after.find('(').unwrap_or(after.len());
            let word_text = &after[..next_open];
            rest = &after[next_open..];

            let mut mp = meta.split(',');
            if let (Some(w_start), Some(w_dur)) = (
                mp.next().and_then(|s| s.parse::<f32>().ok()),
                mp.next().and_then(|s| s.parse::<f32>().ok()),
            ) {
                words.push(LyricWord {
                    start_secs: w_start / 1000.0,
                    end_secs: (w_start + w_dur) / 1000.0,
                    text: word_text.to_string(),
                });
            }
        }

        let text = words.iter().map(|w| w.text.as_str()).collect::<String>();
        if text.trim().is_empty() {
            continue;
        }
        lines.push(LyricLine {
            start_secs: start_ms / 1000.0,
            end_secs: (start_ms + dur_ms) / 1000.0,
            text: text.trim().to_string(),
            words,
        });
    }

    Lyrics {
        has_word_sync: lines.iter().any(|l| !l.words.is_empty()),
        is_synced: !lines.is_empty(),
        lines,
    }
}

fn search_lrclib(title: &str, artist: &str) -> Vec<OnlineLyricCandidate> {
    let mut out = Vec::new();
    let url = if artist.trim().is_empty() {
        format!("https://lrclib.net/api/search?q={}", url_encode(title))
    } else {
        format!(
            "https://lrclib.net/api/search?track_name={}&artist_name={}",
            url_encode(title),
            url_encode(artist)
        )
    };

    let mut arr = http_get_json(&url)
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default();

    if arr.is_empty() && !artist.trim().is_empty() {
        let fallback_url = format!(
            "https://lrclib.net/api/search?q={}",
            url_encode(&format!("{artist} {title}"))
        );
        arr = http_get_json(&fallback_url)
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default();
    }

    for (idx, item) in arr.into_iter().take(10).enumerate() {
        let synced = item
            .get("syncedLyrics")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty());
        let plain = item
            .get("plainLyrics")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty());
        let Some(raw) = synced.or(plain) else {
            continue;
        };
        let mut lyrics = crate::lyrics::parse_lrc(raw);
        lyrics.lines.retain(|l| !l.text.trim().is_empty() || !l.words.is_empty());
        if lyrics.lines.is_empty() {
            continue;
        }
        let id_num = item.get("id").and_then(|v| v.as_i64()).unwrap_or(idx as i64);
        out.push(OnlineLyricCandidate {
            id: format!("lrclib:{id_num}"),
            source: "LRCLIB".to_string(),
            title: item
                .get("trackName")
                .and_then(|v| v.as_str())
                .unwrap_or(title)
                .to_string(),
            artist: item
                .get("artistName")
                .and_then(|v| v.as_str())
                .unwrap_or(artist)
                .to_string(),
            duration_secs: item
                .get("duration")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0) as f32,
            lyrics,
        });
    }
    out
}

fn search_netease(title: &str, artist: &str) -> Vec<OnlineLyricCandidate> {
    let mut out = Vec::new();
    let q = url_encode(format!("{title} {artist}").trim());
    let search_url = format!(
        "https://music.163.com/api/cloudsearch/pc?s={q}&type=1&limit=6&offset=0"
    );
    let Some(json) = http_get_json(&search_url) else {
        return out;
    };
    let Some(songs) = json
        .get("result")
        .and_then(|r| r.get("songs"))
        .and_then(|s| s.as_array())
    else {
        return out;
    };

    for song in songs.iter().take(6) {
        let Some(song_id) = song.get("id").and_then(|v| v.as_i64()) else {
            continue;
        };
        let s_title = song
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or(title)
            .to_string();
        let s_artist = song
            .get("ar")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|a| a.get("name").and_then(|n| n.as_str()))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_else(|| artist.to_string());
        let dur_secs = song
            .get("dt")
            .and_then(|v| v.as_f64())
            .map(|ms| (ms / 1000.0) as f32)
            .unwrap_or(0.0);

        let lyr_url = format!(
            "https://music.163.com/api/song/lyric?id={song_id}&lv=1&yv=1&tv=-1"
        );
        let Some(lyr_json) = http_get_json(&lyr_url) else {
            continue;
        };
        let yrc_raw = lyr_json
            .get("yrc")
            .and_then(|y| y.get("lyric"))
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty());
        let lrc_raw = lyr_json
            .get("lrc")
            .and_then(|y| y.get("lyric"))
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty());

        let lyrics = if let Some(yrc) = yrc_raw {
            let parsed = parse_yrc(yrc);
            if !parsed.lines.is_empty() {
                parsed
            } else if let Some(lrc) = lrc_raw {
                crate::lyrics::parse_lrc(lrc)
            } else {
                continue;
            }
        } else if let Some(lrc) = lrc_raw {
            crate::lyrics::parse_lrc(lrc)
        } else {
            continue;
        };

        if lyrics.lines.is_empty() {
            continue;
        }

        out.push(OnlineLyricCandidate {
            id: format!("netease:{song_id}"),
            source: "NetEase".to_string(),
            title: s_title,
            artist: s_artist,
            duration_secs: dur_secs,
            lyrics,
        });
    }
    out
}

pub fn search_online_lyrics(
    title: &str,
    artist: &str,
    target_duration: f32,
) -> Vec<OnlineLyricCandidate> {
    let mut all = search_lrclib(title, artist);
    all.extend(search_netease(title, artist));

    all.sort_by(|a, b| {
        b.lyrics
            .has_word_sync
            .cmp(&a.lyrics.has_word_sync)
            .then_with(|| b.lyrics.is_synced.cmp(&a.lyrics.is_synced))
            .then_with(|| {
                let da = if a.duration_secs > 0.0 && target_duration > 0.0 {
                    (a.duration_secs - target_duration).abs()
                } else {
                    9999.0
                };
                let db = if b.duration_secs > 0.0 && target_duration > 0.0 {
                    (b.duration_secs - target_duration).abs()
                } else {
                    9999.0
                };
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
    });
    all
}
