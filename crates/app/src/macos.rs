//! What Electron does on macOS and Tauri does not: float above full screen apps, animate the
//! window, and tell monitors apart.

use std::ffi::c_void;

use mini_video_me_core::{Bounds, displays::Display};
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSMenu, NSScreen, NSScreenSaverWindowLevel, NSStatusItem, NSWindow, NSWindowCollectionBehavior,
};
use objc2_foundation::{NSNumber, NSPoint, NSRect, NSSize, ns_string};
use tauri::{ActivationPolicy, AppHandle, WebviewWindow};

/// Runs `with` on the window's `NSWindow`; does nothing once the window is closed.
fn native<T>(window: &WebviewWindow, with: impl FnOnce(&NSWindow) -> T) -> Option<T> {
    // AppKit only answers on the main thread, which is where every event is handled.
    MainThreadMarker::new()?;
    let pointer = window.ns_window().ok()?.cast::<NSWindow>();
    // SAFETY: Tauri returns the window's own NSWindow, which it keeps alive as long as `window`,
    // and this is the main thread.
    unsafe { pointer.as_ref() }.map(with)
}

/// Creates the window with `create`, able to show up over the full screen apps of other people.
///
/// Only an app without a dock icon may join another app's full screen space, and macOS decides
/// when the window is created. Electron also becomes one for a moment; the window keeps the right.
pub fn create_overlay(
    app: &AppHandle,
    create: impl FnOnce() -> tauri::Result<WebviewWindow>,
) -> tauri::Result<WebviewWindow> {
    app.set_activation_policy(ActivationPolicy::Accessory)?;
    let window = create()?;

    native(&window, |it| {
        it.setLevel(NSScreenSaverWindowLevel);
        it.setCollectionBehavior(
            it.collectionBehavior()
                | NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary,
        );
        it.orderFrontRegardless();
    });

    app.set_activation_policy(ActivationPolicy::Regular)?;
    Ok(window)
}

/// Hands the menu over to macOS, which then opens it whichever way the icon is pressed.
///
/// Tauri covers the icon with a view of its own that opens the menu, but only on real clicks.
/// VoiceOver and the apps that tidy up the menu bar press the icon without one.
pub fn attach_menu(item: &NSStatusItem, menu: *mut c_void) {
    let Some(marker) = MainThreadMarker::new() else {
        return;
    };
    // SAFETY: the pointer comes from a menu that was just built, and the item retains it.
    item.setMenu(unsafe { menu.cast::<NSMenu>().as_ref() });

    if let Some(button) = item.button(marker) {
        for view in button.subviews() {
            if view.class().name() == c"TaoTrayTarget" {
                view.removeFromSuperview();
            }
        }
    }
}

/// AppKit measures from the bottom left of the primary monitor, upwards. This turns a rectangle
/// around, in either direction.
fn flip(rect: NSRect, primary_height: f64) -> Bounds {
    Bounds {
        x: rect.origin.x,
        y: primary_height - rect.origin.y - rect.size.height,
        width: rect.size.width,
        height: rect.size.height,
    }
}

fn primary_height() -> f64 {
    MainThreadMarker::new()
        .and_then(|marker| NSScreen::screens(marker).firstObject())
        .map_or(0.0, |it| it.frame().size.height)
}

pub fn bounds(window: &WebviewWindow) -> Bounds {
    native(window, |it| flip(it.frame(), primary_height())).unwrap_or_default()
}

pub fn center(window: &WebviewWindow, width: f64, height: f64) {
    native(window, |it| {
        it.setContentSize(NSSize::new(width, height));
        it.center();
    });
}

pub fn set_bounds(window: &WebviewWindow, bounds: Bounds, animate: bool) {
    let y = primary_height() - bounds.y - bounds.height;
    let frame = NSRect::new(
        NSPoint::new(bounds.x, y),
        NSSize::new(bounds.width, bounds.height),
    );

    native(window, |it| {
        it.setFrame_display_animate(frame, true, animate);
        // The shadow follows the shape of the content, which changes along with the size.
        it.invalidateShadow();
    });
}

pub fn displays() -> Vec<Display> {
    let Some(marker) = MainThreadMarker::new() else {
        return Vec::new();
    };
    let height = primary_height();

    NSScreen::screens(marker)
        .iter()
        .map(|screen| {
            let id = screen
                .deviceDescription()
                .objectForKey(ns_string!("NSScreenNumber"))
                .and_then(|it| it.downcast::<NSNumber>().ok());

            Display {
                id: id.map_or(0, |it| it.as_u32()),
                name: None,
                bounds: flip(screen.frame(), height),
                work_area: flip(screen.visibleFrame(), height),
            }
        })
        .collect()
}
