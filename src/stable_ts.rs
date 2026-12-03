use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

const STABLE_TS_SCRIPT: &str = r#"
import sys
import stable_whisper

audio_path = sys.argv[1]
out_path = sys.argv[2]
model_name = sys.argv[3]
models_dir = sys.argv[4]
plain_lyrics = sys.stdin.read().strip()

def fmt_ts(sec: float) -> str:
    sec = max(0.0, float(sec))
    mins = int(sec // 60)
    rem = sec - mins * 60
    return f"{mins:02d}:{rem:05.2f}"

model = stable_whisper.load_model(model_name, download_root=models_dir)
if not plain_lyrics:
    sys.stderr.write("No lyrics text provided for forced alignment\n")
    sys.exit(2)

lang = "en"
try:
    import whisper
    audio = whisper.pad_or_trim(whisper.load_audio(audio_path))
    mel = whisper.log_mel_spectrogram(audio, n_mels=model.dims.n_mels).to(model.device)
    _, probs = model.detect_language(mel)
    if probs:
        lang = max(probs, key=probs.get)
except Exception:
    pass

result = model.align(audio_path, plain_lyrics, language=lang)

lines = []
for seg in result.segments:
    words = getattr(seg, "words", None) or []
    if words:
        line_start = fmt_ts(words[0].start)
        parts = [f"<{fmt_ts(w.start)}>{w.word.strip()}" for w in words if w.word.strip()]
        if parts:
            lines.append(f"[{line_start}]" + " ".join(parts))
    else:
        txt = (getattr(seg, "text", "") or "").strip()
        if txt:
            lines.append(f"[{fmt_ts(seg.start)}]{txt}")

with open(out_path, "w", encoding="utf-8") as f:
    f.write("\n".join(lines) + "\n")
"#;

pub fn generate_enhanced_lrc(
    audio_path: &Path,
    existing_plain_lyrics: Option<&str>,
    model_name: &str,
) -> Result<PathBuf, String> {
    let Some(lyrics_text) = existing_plain_lyrics.map(str::trim).filter(|s| !s.is_empty()) else {
        return Err("No lyrics available to align".to_string());
    };
    let out_path = audio_path.with_extension("lrc");
    let models_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("models")))
        .unwrap_or_else(|| PathBuf::from("models"));
    let _ = std::fs::create_dir_all(&models_dir);

    let audio_str = audio_path.to_string_lossy().to_string();
    let out_str = out_path.to_string_lossy().to_string();
    let models_str = models_dir.to_string_lossy().to_string();

    let uv_attempt = run_python_cmd(
        "uv",
        &[
            "run",
            "--with",
            "stable-ts",
            "python",
            "-c",
            STABLE_TS_SCRIPT,
            &audio_str,
            &out_str,
            model_name,
            &models_str,
        ],
        Some(lyrics_text),
    );

    match uv_attempt {
        Ok(()) => Ok(out_path),
        Err(uv_err) => {
            // Fallback to system python if uv is not installed/available
            let py_attempt = run_python_cmd(
                "python",
                &[
                    "-c",
                    STABLE_TS_SCRIPT,
                    &audio_str,
                    &out_str,
                    model_name,
                    &models_str,
                ],
                Some(lyrics_text),
            );
            match py_attempt {
                Ok(()) => Ok(out_path),
                Err(py_err) => Err(format!("uv: {uv_err} | python: {py_err}")),
            }
        }
    }
}

fn run_python_cmd(
    bin: &str,
    args: &[&str],
    stdin_text: Option<&str>,
) -> Result<(), String> {
    let mut cmd = Command::new(bin);
    cmd.args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to spawn {bin}: {e}"))?;

    if let Some(mut stdin) = child.stdin.take()
        && let Some(text) = stdin_text
    {
        let _ = stdin.write_all(text.as_bytes());
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("Failed waiting for {bin}: {e}"))?;

    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let last_line = stderr
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("unknown error")
            .trim();
        Err(last_line.to_string())
    }
}
