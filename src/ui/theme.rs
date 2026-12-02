pub const APP_CSS: &str = r#"
:root {
  --bg: #050505;
  --bg-elevated: #0c0c0d;
  --bg-hover: #141416;
  --border: #222226;
  --text: #ffffff;
  --text-muted: #d4d4d8;
  --text-dim: #8a8a93;
  --accent: #ff7300;
}

* {
  box-sizing: border-box;
  margin: 0;
  padding: 0;
  user-select: none;
}

html, body, #main {
  width: 100%;
  height: 100%;
  background: var(--bg);
  color: var(--text);
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
  overflow: hidden;
}

.app-root {
  position: relative;
  width: 100vw;
  height: 100vh;
  display: flex;
  flex-direction: column;
  background: var(--bg);
  color: var(--text);
  overflow: hidden;
}

.bg-grid {
  position: fixed;
  inset: 0;
  pointer-events: none;
  background-image:
    linear-gradient(to right, rgba(255, 255, 255, 0.04) 1px, transparent 1px),
    linear-gradient(to bottom, rgba(255, 255, 255, 0.04) 1px, transparent 1px);
  background-size: 40px 40px;
  mask-image: radial-gradient(ellipse 80% 70% at 50% 20%, black 20%, transparent 100%);
  -webkit-mask-image: radial-gradient(ellipse 80% 70% at 50% 20%, black 20%, transparent 100%);
  z-index: 0;
}

.bg-glow {
  position: fixed;
  inset: 0;
  pointer-events: none;
  background: radial-gradient(circle 620px at 50% 0%, rgba(255, 115, 0, 0.16), transparent 70%);
  z-index: 0;
}

.workspace {
  position: relative;
  z-index: 1;
  flex: 1;
  display: flex;
  min-height: 0;
  overflow: hidden;
}

.sidebar {
  width: 260px;
  min-width: 220px;
  background: rgba(12, 12, 13, 0.88);
  border-right: 1px solid var(--border);
  display: flex;
  flex-direction: column;
  min-height: 0;
}

.sidebar-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 14px 10px;
  border-bottom: 1px solid var(--border);
}

.brand-title {
  font-size: 14px;
  font-weight: 700;
  letter-spacing: 0.02em;
  color: var(--text);
}

.brand-accent {
  color: var(--accent);
}

.btn-primary {
  background: var(--accent);
  color: #050505;
  border: none;
  border-radius: 6px;
  padding: 5px 10px;
  font-size: 12px;
  font-weight: 700;
  cursor: pointer;
}

.btn-primary:hover {
  filter: brightness(1.08);
}

.btn-ghost {
  background: transparent;
  color: var(--text-muted);
  border: 1px solid var(--border);
  border-radius: 6px;
  padding: 5px 10px;
  font-size: 12px;
  cursor: pointer;
}

.btn-ghost:hover {
  background: var(--bg-hover);
  color: var(--text);
}

.btn-ghost.active {
  border-color: var(--accent);
  color: var(--accent);
  background: rgba(255, 115, 0, 0.12);
}

.sidebar-tree {
  flex: 1;
  overflow-y: auto;
  padding: 8px;
}

.tree-row {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 6px 8px;
  border-radius: 6px;
  cursor: pointer;
  font-size: 13px;
  color: var(--text-muted);
}

.tree-row:hover {
  background: var(--bg-hover);
  color: var(--text);
}

.tree-row.active {
  background: rgba(255, 115, 0, 0.16);
  color: var(--accent);
  font-weight: 600;
}

.tree-toggle {
  width: 16px;
  text-align: center;
  color: var(--text-dim);
  font-size: 11px;
}

.tree-label {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.tree-remove {
  background: transparent;
  border: none;
  color: var(--text-dim);
  cursor: pointer;
  font-size: 13px;
  padding: 0 4px;
}

.tree-remove:hover {
  color: #f87171;
}

.main-panel {
  flex: 1;
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  background: rgba(5, 5, 5, 0.65);
}

.toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 16px;
  border-bottom: 1px solid var(--border);
  gap: 12px;
}

.tabs {
  display: flex;
  gap: 6px;
}

.tab-btn {
  background: transparent;
  color: var(--text-dim);
  border: 1px solid transparent;
  border-radius: 6px;
  padding: 6px 12px;
  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;
}

.tab-btn:hover {
  background: var(--bg-hover);
  color: var(--text-muted);
}

.tab-btn.active {
  background: var(--bg-elevated);
  border-color: var(--border);
  color: var(--accent);
}

.view-toggle {
  display: flex;
  gap: 6px;
}

.content-scroll {
  flex: 1;
  overflow-y: auto;
  padding: 14px 16px;
}

.empty-state {
  color: var(--text-dim);
  font-size: 13px;
  padding: 40px 20px;
  text-align: center;
}

.track-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.track-row {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 8px 10px;
  border-radius: 8px;
  border: 1px solid transparent;
  cursor: pointer;
}

.track-row:hover {
  background: var(--bg-hover);
  border-color: var(--border);
}

.track-row.playing {
  background: rgba(255, 115, 0, 0.12);
  border-color: rgba(255, 115, 0, 0.4);
}

.cover-thumb {
  width: 38px;
  height: 38px;
  border-radius: 6px;
  object-fit: cover;
  background: var(--bg-elevated);
  border: 1px solid var(--border);
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--text-dim);
  font-size: 14px;
  flex-shrink: 0;
}

.track-meta {
  flex: 1;
  min-width: 0;
}

.track-title {
  font-size: 13px;
  font-weight: 600;
  color: var(--text);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.track-row.playing .track-title {
  color: var(--accent);
}

.track-sub {
  font-size: 11.5px;
  color: var(--text-dim);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.track-dur {
  font-size: 12px;
  color: var(--text-dim);
  width: 46px;
  text-align: right;
}

.cards-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(168px, 1fr));
  gap: 12px;
}

.track-card {
  background: var(--bg-elevated);
  border: 1px solid var(--border);
  border-radius: 10px;
  padding: 10px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  cursor: pointer;
}

.track-card:hover {
  background: var(--bg-hover);
  border-color: rgba(255, 115, 0, 0.4);
}

.track-card.playing {
  border-color: var(--accent);
}

.card-cover {
  width: 100%;
  aspect-ratio: 1;
  border-radius: 7px;
  object-fit: cover;
  background: #141416;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--text-dim);
  font-size: 26px;
}

.bottom-bar {
  position: relative;
  z-index: 2;
  height: 76px;
  background: rgba(12, 12, 13, 0.96);
  border-top: 1px solid var(--border);
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 18px;
  gap: 16px;
}

.now-playing {
  display: flex;
  align-items: center;
  gap: 12px;
  width: 260px;
  min-width: 180px;
}

.controls-center {
  flex: 1;
  max-width: 520px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
}

.transport-btns {
  display: flex;
  align-items: center;
  gap: 10px;
}

.play-btn {
  width: 34px;
  height: 34px;
  border-radius: 999px;
  border: none;
  background: var(--accent);
  color: #050505;
  font-weight: 700;
  font-size: 13px;
  cursor: pointer;
}

.play-btn:hover {
  filter: brightness(1.08);
}

.seek-row {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 11px;
  color: var(--text-dim);
}

.range-slider {
  flex: 1;
  accent-color: var(--accent);
  cursor: pointer;
}

.right-controls {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 220px;
  justify-content: flex-end;
}

.lyrics-overlay {
  position: relative;
  z-index: 1;
  flex: 1;
  display: flex;
  flex-direction: column;
  min-height: 0;
  padding: 24px 36px;
}

.lyrics-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 20px;
}

.lyrics-body {
  flex: 1;
  display: flex;
  gap: 36px;
  min-height: 0;
}

.lyrics-art-col {
  width: 280px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  align-items: center;
  justify-content: center;
}

.lyrics-art {
  width: 240px;
  height: 240px;
  border-radius: 14px;
  object-fit: cover;
  border: 1px solid var(--border);
  background: var(--bg-elevated);
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 48px;
  color: var(--text-dim);
}

.lyrics-lines {
  flex: 1;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 24px 12px;
}

.lyric-line {
  font-size: 20px;
  font-weight: 600;
  color: var(--text-dim);
  cursor: pointer;
  line-height: 1.4;
}

.lyric-line:hover {
  color: var(--text-muted);
}

.lyric-line.active {
  font-size: 26px;
  color: var(--text);
}

.lyric-word.active {
  color: var(--accent);
}
"#;
