//! Everything that happens reaches [`MainProcess`] from here, one event at a time, on the main
//! thread.
//!
//! Moving a window makes the system report that it moved, often before the call that moved it
//! returns. A queue lets the event that is being handled finish first.

use std::{
    collections::VecDeque,
    sync::{Mutex, MutexGuard, PoisonError},
};

use mini_video_me_core::{Action, MainProcess, Shortcut, VideoDevice, store};
use tauri::{AppHandle, Manager};

use crate::desktop::Desktop;

pub enum Event {
    Shortcut(Shortcut),
    Menu(Action),
    Cameras(Vec<VideoDevice>),
    ActiveCamera(String),
    ToggleSize,
    OpenPreferences,
    WindowMoved,
    ResetConfirmed,
    /// Someone edited the file.
    PreferencesChanged,
    /// The settings window did.
    PreferencesSaved,
    PauseShortcuts(bool),
    ResumeWatching,
}

#[derive(Default)]
pub struct Events {
    queue: Mutex<VecDeque<Event>>,
    process: Mutex<Option<MainProcess<Desktop>>>,
}

impl Events {
    fn queue(&self) -> MutexGuard<'_, VecDeque<Event>> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn next(&self) -> Option<Event> {
        self.queue().pop_front()
    }
}

/// Starts the main process, holding back the events its first steps cause.
pub fn launch(
    app: &AppHandle,
    start: impl FnOnce() -> store::Result<MainProcess<Desktop>>,
) -> store::Result<()> {
    let events = app.state::<Events>();
    {
        let mut process = events
            .process
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        *process = Some(start()?);
    }
    handle_pending(app);
    Ok(())
}

/// Hands an event over. Can be called from any thread.
pub fn send(app: &AppHandle, event: Event) {
    app.state::<Events>().queue().push_back(event);

    let handle = app.clone();
    let _ = app.run_on_main_thread(move || handle_pending(&handle));
}

fn handle_pending(app: &AppHandle) {
    let events = app.state::<Events>();

    // Taken when an event causes another: whoever holds it gets to that one next.
    let Ok(mut slot) = events.process.try_lock() else {
        return;
    };

    while let Some(process) = slot.as_mut() {
        let Some(event) = events.next() else { return };

        let result = match event {
            Event::Shortcut(shortcut) => process.on_shortcut(shortcut),
            Event::Menu(action) => process.on_menu(action),
            Event::Cameras(cameras) => process.on_cameras(cameras),
            Event::ActiveCamera(id) => process.on_active_camera(id),
            Event::ToggleSize => process.on_toggle_size(),
            Event::OpenPreferences => {
                process.open_preferences();
                Ok(())
            }
            Event::WindowMoved => process.on_window_moved(),
            Event::ResetConfirmed => process.confirm_reset(),
            Event::PreferencesChanged => {
                process.on_store_file_changed();
                Ok(())
            }
            Event::PreferencesSaved => match slot.take().map(MainProcess::relaunch) {
                Some(Ok(process)) => {
                    *slot = Some(process);
                    Ok(())
                }
                // Starting from scratch shows what is wrong with the file.
                _ => {
                    app.request_restart();
                    return;
                }
            },
            Event::PauseShortcuts(paused) => {
                process.host().unregister_shortcuts();
                if paused {
                    Ok(())
                } else {
                    process.register_shortcuts()
                }
            }
            Event::ResumeWatching => {
                process.resume_watching();
                Ok(())
            }
        };

        if let Err(error) = result {
            eprintln!("{error}");
        }
    }
}
