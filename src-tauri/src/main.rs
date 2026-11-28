// Versecut desktop: the storyboard itself is the web page in /dist.
// This small Rust side only does what a web page can't: real files on disk.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use std::path::{Path, PathBuf};
use tauri::Manager;

/// Read a song file (or an old .json backup).
#[tauri::command]
fn read_text(path: String) -> Result<String, String> {
    fs::read_to_string(&path).map_err(|e| e.to_string())
}

/// Save a song. Written to a temporary file first, then swapped in,
/// so a crash in the middle of saving can never leave a half-written song.
#[tauri::command]
fn write_text(path: String, contents: String) -> Result<(), String> {
    let target = PathBuf::from(&path);
    let mut tmp = target.clone().into_os_string();
    tmp.push(".saving");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, contents.as_bytes()).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &target).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        e.to_string()
    })
}

#[tauri::command]
fn file_exists(path: String) -> bool {
    Path::new(&path).is_file()
}

/// Where backups go: the folder you chose in File → Backups folder,
/// otherwise "Versecut Backups" next to the song,
/// or Documents\Versecut\Backups for a song that was never saved.
fn backup_dir(
    app: &tauri::AppHandle,
    song_path: &Option<String>,
    custom_dir: &Option<String>,
) -> Result<PathBuf, String> {
    if let Some(cd) = custom_dir.as_ref().filter(|s| !s.is_empty()) {
        return Ok(PathBuf::from(cd));
    }
    if let Some(sp) = song_path.as_ref().filter(|s| !s.is_empty()) {
        if let Some(parent) = Path::new(sp).parent() {
            return Ok(parent.join("Versecut Backups"));
        }
    }
    let docs = app.path().document_dir().map_err(|e| e.to_string())?;
    Ok(docs.join("Versecut").join("Backups"))
}

/// Tell the app where backups for this song go (shown in the File menu).
#[tauri::command]
fn backup_location(
    app: tauri::AppHandle,
    song_path: Option<String>,
    custom_dir: Option<String>,
) -> Result<String, String> {
    Ok(backup_dir(&app, &song_path, &custom_dir)?
        .to_string_lossy()
        .to_string())
}

/// Write a dated backup and keep only the newest `keep` backups of this song.
#[tauri::command]
fn write_backup(
    app: tauri::AppHandle,
    song_path: Option<String>,
    custom_dir: Option<String>,
    prefix: String,
    name: String,
    contents: String,
    keep: usize,
) -> Result<String, String> {
    let dir = backup_dir(&app, &song_path, &custom_dir)?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join(&name);
    fs::write(&file, contents.as_bytes()).map_err(|e| e.to_string())?;

    // tidy up: names end with a sortable date, so alphabetical = oldest first
    let mut mine: Vec<PathBuf> = fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with(&prefix) && n.ends_with(".versecut"))
                .unwrap_or(false)
        })
        .collect();
    mine.sort();
    let keep = keep.max(1);
    if mine.len() > keep {
        for old in &mine[..mine.len() - keep] {
            let _ = fs::remove_file(old);
        }
    }
    Ok(file.to_string_lossy().to_string())
}

/// Open the backups folder in Explorer (created if it doesn't exist yet).
#[tauri::command]
fn show_backups(
    app: tauri::AppHandle,
    song_path: Option<String>,
    custom_dir: Option<String>,
) -> Result<(), String> {
    let dir = backup_dir(&app, &song_path, &custom_dir)?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::process::Command::new("explorer")
        .arg(&dir)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// The file Windows asked us to open (double-click on a .versecut file).
#[tauri::command]
fn launch_file() -> Option<String> {
    std::env::args()
        .skip(1)
        .find(|a| !a.starts_with('-') && Path::new(a).is_file())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            read_text,
            write_text,
            file_exists,
            write_backup,
            show_backups,
            backup_location,
            launch_file
        ])
        .run(tauri::generate_context!())
        .expect("error while running Versecut");
}
