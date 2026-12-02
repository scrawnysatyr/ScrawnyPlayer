use crate::model::{LyricLine, LyricWord, Lyrics};

/// Parse a timestamp like `mm:ss.xx` or `mm:ss.xxx` or `mm:ss` into seconds.
fn parse_timestamp(raw: &str) -> Option<f32> {
    let raw = raw.trim();
    let (min_str, sec_str) = raw.split_once(':')?;
    let mins: f32 = min_str.parse().ok()?;
    let secs: f32 = sec_str.parse().ok()?;
    if mins.is_finite() && secs.is_finite() && mins >= 0.0 && secs >= 0.0 {
        Some(mins * 60.0 + secs)
    } else {
        None
    }
}

/// Extract leading `[mm:ss.xx]` timestamps from a line, returning `(timestamps, remainder)`.
fn extract_line_timestamps(line: &str) -> (Vec<f32>, &str) {
    let mut timestamps = Vec::new();
    let mut rest = line.trim();
    while rest.starts_with('[') {
        if let Some(end) = rest.find(']') {
            let inner = &rest[1..end];
            if let Some(ts) = parse_timestamp(inner) {
                timestamps.push(ts);
                rest = rest[end + 1..].trim_start();
                continue;
            }
        }
        break;
    }
    (timestamps, rest)
}

/// Parse Enhanced LRC word tags `<mm:ss.xx>word` from a line body.
/// Returns `Some((plain_text, words))` if at least one `<...>` timestamp tag is found.
fn parse_word_tags(body: &str, line_start: f32) -> Option<(String, Vec<LyricWord>)> {
    if !body.contains('<') {
        return None;
    }

    let mut words = Vec::new();
    let mut plain = String::new();
    let mut rest = body;
    let mut found_tag = false;

    // Handle any leading text before first `<`
    if let Some(first_lt) = rest.find('<') {
        let prefix = rest[..first_lt].trim();
        if !prefix.is_empty() {
            plain.push_str(prefix);
            words.push(LyricWord {
                start_secs: line_start,
                end_secs: line_start,
                text: prefix.to_string(),
            });
        }
        rest = &rest[first_lt..];
    }

    while let Some(lt) = rest.find('<') {
        if let Some(gt) = rest[lt..].find('>') {
            let tag = &rest[lt + 1..lt + gt];
            if let Some(ts) = parse_timestamp(tag) {
                found_tag = true;
                let after = &rest[lt + gt + 1..];
                let next_lt = after.find('<').unwrap_or(after.len());
                let segment = &after[..next_lt];
                let trimmed = segment.trim();
                if !trimmed.is_empty() {
                    if !plain.is_empty() {
                        plain.push(' ');
                    }
                    plain.push_str(trimmed);
                    words.push(LyricWord {
                        start_secs: ts,
                        end_secs: ts,
                        text: trimmed.to_string(),
                    });
                }
                rest = &after[next_lt..];
                continue;
            }
        }
        break;
    }

    if found_tag && !words.is_empty() {
        Some((plain, words))
    } else {
        None
    }
}

/// Build proportional word timings when a synced line has no `<mm:ss.xx>` word tags.
fn build_proportional_words(text: &str, start: f32, end: f32) -> Vec<LyricWord> {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    if tokens.is_empty() {
        return Vec::new();
    }
    let duration = (end - start).max(0.2);
    let total_chars: usize = tokens.iter().map(|t| t.chars().count().max(1)).sum();
    let mut cursor = start;
    let mut words = Vec::with_capacity(tokens.len());

    for token in tokens {
        let weight = token.chars().count().max(1) as f32 / total_chars as f32;
        let word_dur = duration * weight;
        words.push(LyricWord {
            start_secs: cursor,
            end_secs: cursor + word_dur,
            text: token.to_string(),
        });
        cursor += word_dur;
    }
    words
}

/// Parse LRC (standard, enhanced word-sync, or plain unsynced text) into `Lyrics`.
pub fn parse_lrc(input: &str) -> Lyrics {
    let mut synced_lines: Vec<(LyricLine, bool)> = Vec::new();
    let mut plain_lines: Vec<String> = Vec::new();
    let mut has_word_sync = false;

    for raw_line in input.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let (timestamps, body) = extract_line_timestamps(trimmed);
        if !timestamps.is_empty() {
            for ts in timestamps {
                if let Some((plain, words)) = parse_word_tags(body, ts) {
                    has_word_sync = true;
                    synced_lines.push((
                        LyricLine {
                            start_secs: ts,
                            end_secs: ts + 4.0,
                            text: plain,
                            words,
                        },
                        true,
                    ));
                } else {
                    synced_lines.push((
                        LyricLine {
                            start_secs: ts,
                            end_secs: ts + 4.0,
                            text: body.to_string(),
                            words: Vec::new(),
                        },
                        false,
                    ));
                }
            }
        } else if trimmed.starts_with('[') && trimmed.ends_with(']') {
            // Skip metadata tags like [ar:...], [ti:...], [al:...]
            continue;
        } else {
            plain_lines.push(trimmed.to_string());
        }
    }

    if !synced_lines.is_empty() {
        synced_lines.sort_by(|a, b| a.0.start_secs.total_cmp(&b.0.start_secs));

        let len = synced_lines.len();
        for i in 0..len {
            let next_start = if i + 1 < len {
                synced_lines[i + 1].0.start_secs
            } else {
                synced_lines[i].0.start_secs + 4.0
            };
            synced_lines[i].0.end_secs = next_start.max(synced_lines[i].0.start_secs + 0.2);

            let line_end = synced_lines[i].0.end_secs;
            let line_start = synced_lines[i].0.start_secs;
            let explicit_words = synced_lines[i].1;

            if explicit_words {
                let wlen = synced_lines[i].0.words.len();
                for wi in 0..wlen {
                    let w_next = if wi + 1 < wlen {
                        synced_lines[i].0.words[wi + 1].start_secs
                    } else {
                        line_end
                    };
                    let w_start = synced_lines[i].0.words[wi].start_secs;
                    synced_lines[i].0.words[wi].end_secs = w_next.max(w_start + 0.05);
                }
            } else {
                let text = synced_lines[i].0.text.clone();
                synced_lines[i].0.words = build_proportional_words(&text, line_start, line_end);
            }
        }

        Lyrics {
            lines: synced_lines.into_iter().map(|(l, _)| l).collect(),
            is_synced: true,
            has_word_sync,
        }
    } else {
        let lines = plain_lines
            .into_iter()
            .map(|text| LyricLine {
                start_secs: 0.0,
                end_secs: 0.0,
                text,
                words: Vec::new(),
            })
            .collect();
        Lyrics {
            lines,
            is_synced: false,
            has_word_sync: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standard_lrc_with_proportional_words() {
        let lrc = "\
[ti:Test Song]
[00:01.50]Hello world
[00:04.00]Second line here";
        let parsed = parse_lrc(lrc);
        assert!(parsed.is_synced);
        assert!(!parsed.has_word_sync);
        assert_eq!(parsed.lines.len(), 2);
        assert!((parsed.lines[0].start_secs - 1.5).abs() < 0.001);
        assert!((parsed.lines[0].end_secs - 4.0).abs() < 0.001);
        assert_eq!(parsed.lines[0].words.len(), 2);
        assert_eq!(parsed.lines[0].words[0].text, "Hello");
        assert_eq!(parsed.lines[0].words[1].text, "world");
    }

    #[test]
    fn parses_enhanced_word_sync_lrc() {
        let lrc = "[00:10.00]<00:10.00>We <00:10.50>will <00:11.00>rock\n[00:12.50]<00:12.50>you";
        let parsed = parse_lrc(lrc);
        assert!(parsed.is_synced);
        assert!(parsed.has_word_sync);
        assert_eq!(parsed.lines.len(), 2);
        assert_eq!(parsed.lines[0].text, "We will rock");
        assert_eq!(parsed.lines[0].words.len(), 3);
        assert!((parsed.lines[0].words[0].start_secs - 10.0).abs() < 0.001);
        assert!((parsed.lines[0].words[0].end_secs - 10.5).abs() < 0.001);
        assert!((parsed.lines[0].words[2].end_secs - 12.5).abs() < 0.001);
    }

    #[test]
    fn parses_unsynced_plain_lyrics() {
        let text = "Line one\nLine two";
        let parsed = parse_lrc(text);
        assert!(!parsed.is_synced);
        assert!(!parsed.has_word_sync);
        assert_eq!(parsed.lines.len(), 2);
        assert_eq!(parsed.lines[0].text, "Line one");
    }
}
