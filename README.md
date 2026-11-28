# Versecut

Lyric storyboard for music videos: one row per lyric line, with pasted thumbnails, a description of what happens on screen, and notes. Coloured song sections (`**REFRAIN**` from Obsidian becomes a section automatically).

## Install
Go to **Releases** (right side of this page), download `Versecut_…_x64-setup.exe`, run it.
Windows may say "Windows protected your PC" because the app isn't signed: click **More info → Run anyway**.

## Files
- Songs are saved as `.versecut` files (double-click one to open it).
- Old `.json` backups from the browser version open with **File → Open**.
- Automatic backups go to a **Versecut Backups** folder next to each song (last 20 kept). Songs that were never saved back up to `Documents\Versecut\Backups`.

## How it's built
`dist/index.html` is the whole app (a web page). `src-tauri/` wraps it as a Windows program with Tauri 2 (uses the WebView2 engine built into Windows). GitHub Actions builds the installer on every push to `main`.
