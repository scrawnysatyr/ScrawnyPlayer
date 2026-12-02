use crate::lyrics;
use crate::model::{FolderNode, Lyrics, Track};
use lofty::file::AudioFile;
use lofty::prelude::{Accessor, ItemKey, TaggedFileExt};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const AUDIO_EXTS: &[&str] = &["mp3", "flac", "wav", "ogg", "m4a", "aac", "opus"];

fn is_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| AUDIO_EXTS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

fn is_hidden_or_ignored(name: &str) -> bool {
    name.starts_with('.') || name.eq_ignore_ascii_case("System Volume Information") || name == "$RECYCLE.BIN"
}

/// Recursively builds a folder tree containing only folders that hold audio files
/// (directly or in a descendant), excluding any folders in `hidden`.
pub fn build_folder_tree(root: &Path, hidden: &[PathBuf]) -> Option<FolderNode> {
    if hidden.iter().any(|h| h == root) {
        return None;
    }

    let name = root
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| root.display().to_string());

    let mut has_audio_here = false;
    let mut dir_paths = Vec::new();
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.filter_map(|e| e.ok()) {
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            let p = entry.path();
            if ft.is_file() && is_audio_file(&p) {
                has_audio_here = true;
            } else if ft.is_dir()
                && entry
                    .file_name()
                    .to_str()
                    .map(|s| !is_hidden_or_ignored(s))
                    .unwrap_or(false)
            {
                dir_paths.push(p);
            }
        }
    }

    dir_paths.sort_by_key(|p| {
        p.file_name()
            .map(|n| n.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default()
    });

    let mut children = Vec::new();
    for dir in dir_paths {
        if let Some(child) = build_folder_tree(&dir, hidden) {
            children.push(child);
        }
    }

    if !has_audio_here && children.is_empty() {
        return None;
    }

    Some(FolderNode {
        name,
        path: root.to_path_buf(),
        children,
    })
}

/// Recursively scans `folder` for supported audio tracks and reads their metadata via `lofty`.
pub fn scan_folder_tracks(folder: &Path) -> Vec<Track> {
    let mut tracks = Vec::new();
    if !folder.exists() {
        return tracks;
    }

    for entry in WalkDir::new(folder)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if path.is_file() && is_audio_file(path) {
            tracks.push(read_track_metadata(path));
        }
    }

    tracks.sort_by(|a, b| {
        a.title
            .to_ascii_lowercase()
            .cmp(&b.title.to_ascii_lowercase())
    });
    tracks
}

fn read_track_metadata(path: &Path) -> Track {
    let fallback_title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown Track")
        .to_string();

    let mut title = fallback_title;
    let mut artist = "Unknown Artist".to_string();
    let mut album = "Unknown Album".to_string();
    let mut duration_secs = 0.0;
    let mut cover_art = None;
    let mut embedded_lyrics = None;

    if let Ok(tagged_file) = lofty::read_from_path(path) {
        duration_secs = tagged_file.properties().duration().as_secs_f32();
        if let Some(tag) = tagged_file.primary_tag().or_else(|| tagged_file.first_tag()) {
            if let Some(t) = tag.title()
                && !t.trim().is_empty()
            {
                title = t.trim().to_string();
            }
            if let Some(a) = tag.artist()
                && !a.trim().is_empty()
            {
                artist = a.trim().to_string();
            }
            if let Some(al) = tag.album()
                && !al.trim().is_empty()
            {
                album = al.trim().to_string();
            }
            if let Some(pic) = tag.pictures().first() {
                cover_art = Some(pic.data().to_vec());
            }
            if let Some(lyr) = tag.get_string(&ItemKey::Lyrics)
                && !lyr.trim().is_empty()
            {
                embedded_lyrics = Some(lyr.to_string());
            }
        }
    }

    Track {
        path: path.to_path_buf(),
        title,
        artist,
        album,
        duration_secs,
        cover_art,
        embedded_lyrics,
    }
}

/// Loads lyrics from a sidecar `.lrc` file first, falling back to embedded lyrics tags.
pub fn load_lyrics_for_track(track: &Track) -> Lyrics {
    let lrc_path = track.path.with_extension("lrc");
    if lrc_path.is_file()
        && let Ok(content) = std::fs::read_to_string(&lrc_path)
    {
        let parsed = lyrics::parse_lrc(&content);
        if !parsed.lines.is_empty() {
            return parsed;
        }
    }

    if let Some(embedded) = &track.embedded_lyrics {
        let parsed = lyrics::parse_lrc(embedded);
        if !parsed.lines.is_empty() {
            return parsed;
        }
    }

    Lyrics::default()
}
