//! The tray icon and its menu.

use std::{
    collections::HashMap,
    sync::{Mutex, PoisonError},
};

use mini_video_me_core::{Action, Item, Kind, TITLE};
use muda::{
    CheckMenuItem, IconMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu,
    accelerator::Accelerator,
};
use tauri::{
    AppHandle, Manager,
    image::Image,
    tray::{TrayIcon, TrayIconBuilder},
};

use crate::{
    accelerator,
    events::{Event, send},
};

/// What each menu item does, by its id. The click handler reads it.
#[derive(Default)]
struct Actions(Mutex<HashMap<String, Action>>);

pub struct Tray {
    app: AppHandle,
    icon: Image<'static>,
    tray: TrayIcon,
}

impl Tray {
    pub fn new(app: &AppHandle) -> tauri::Result<Self> {
        let icon = Image::from_bytes(include_bytes!("../icons/tray.png"))?;
        app.manage(Actions::default());

        let tray = TrayIconBuilder::with_id("tray")
            .icon(icon.clone())
            .icon_as_template(true)
            .tooltip(TITLE)
            .show_menu_on_left_click(true)
            .on_menu_event(|app, event| {
                let action = {
                    let actions = app.state::<Actions>();
                    let actions = actions.0.lock().unwrap_or_else(PoisonError::into_inner);
                    actions.get(event.id().as_ref()).cloned()
                };
                if let Some(action) = action {
                    send(app, Event::Menu(action));
                }
            })
            .build(app)?;

        Ok(Self {
            app: app.clone(),
            icon,
            tray,
        })
    }

    pub fn set_menu(&self, items: Vec<Item>) -> tauri::Result<()> {
        let app = self.app.clone();
        let icon = self.icon.clone();

        self.tray.with_inner_tray_icon(move |tray| {
            let mut builder = MenuBuilder {
                icon,
                actions: HashMap::new(),
            };
            let menu = Menu::new();
            for item in &items {
                menu.append(&*builder.build(item)?)?;
            }

            *app.state::<Actions>()
                .0
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = builder.actions;

            #[cfg(target_os = "macos")]
            let native = muda::ContextMenu::ns_menu(&menu);
            tray.set_menu(Some(Box::new(menu)));
            #[cfg(target_os = "macos")]
            if let Some(item) = tray.ns_status_item() {
                crate::macos::attach_menu(&item, native);
            }
            Ok(())
        })?
    }
}

struct MenuBuilder {
    icon: Image<'static>,
    actions: HashMap<String, Action>,
}

impl MenuBuilder {
    fn id_for(&mut self, action: &Action) -> String {
        let id = format!("tray-{}", self.actions.len());
        self.actions.insert(id.clone(), action.clone());
        id
    }

    fn build(&mut self, item: &Item) -> tauri::Result<Box<dyn IsMenuItem>> {
        // In a label `&` marks the key that picks the item; doubled, it is just an ampersand.
        let label = item.label.replace('&', "&&");

        Ok(match &item.kind {
            Kind::Title => {
                let (width, height) = (self.icon.width(), self.icon.height());
                let icon = muda::Icon::from_rgba(self.icon.rgba().to_vec(), width, height).ok();
                Box::new(IconMenuItem::new(label, false, icon, None))
            }
            Kind::Separator => Box::new(PredefinedMenuItem::separator()),
            Kind::Button {
                action,
                accelerator,
            } => {
                let accelerator = match action {
                    // What Electron gives to its `quit` role.
                    Action::Quit if !cfg!(windows) => Some("CommandOrControl+Q"),
                    _ => accelerator.as_deref(),
                };
                // Keys Tauri can't read cost the hint, not the item.
                let accelerator = accelerator
                    .and_then(|keys| accelerator::from_electron(keys).parse::<Accelerator>().ok());
                Box::new(MenuItem::with_id(
                    self.id_for(action),
                    label,
                    true,
                    accelerator,
                ))
            }
            Kind::Choice { action, is_current } => Box::new(CheckMenuItem::with_id(
                self.id_for(action),
                label,
                !is_current,
                *is_current,
                None,
            )),
            Kind::Submenu { items, enabled } => {
                let submenu = Submenu::new(label, *enabled);
                for item in items {
                    submenu.append(&*self.build(item)?)?;
                }
                Box::new(submenu)
            }
        })
    }
}
