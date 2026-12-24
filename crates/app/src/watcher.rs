//! Notices when the preferences file is edited.

use std::{error::Error, fs, path::Path, thread, time::Duration, time::SystemTime};

use notify::{RecursiveMode, Watcher};
use tauri::AppHandle;

use crate::events::{Event, send};

/// Editors save in more than one step. Waiting a little avoids reading a file half written.
const SETTLE: Duration = Duration::from_millis(100);

pub fn watch(app: &AppHandle, path: &Path) -> Result<(), Box<dyn Error>> {
    let path = path.canonicalize()?;
    // The folder, because saving often replaces the file with a new one.
    let folder = path
        .parent()
        .ok_or("the preferences have no folder")?
        .to_owned();
    let app = app.clone();
    let mut last_change = modified(&path);

    let (changes, received) = std::sync::mpsc::channel();
    let mut watcher = notify::recommended_watcher(changes)?;
    watcher.watch(&folder, RecursiveMode::NonRecursive)?;

    thread::spawn(move || {
        // Dropping it would stop the notifications.
        let _watcher = watcher;

        for _ in &received {
            thread::sleep(SETTLE);

            // macOS may still report what happened right before the watch started, and reports
            // changes to other files in the folder too: only the date of this one counts.
            let change = modified(&path);
            if change.is_some() && change != last_change {
                last_change = change;
                send(&app, Event::PreferencesChanged);
            }
        }
    });

    Ok(())
}

fn modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|it| it.modified()).ok()
}
