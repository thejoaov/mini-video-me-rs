//! The settings window. The fields are in `settings.html`; each one says which value of
//! `config.json` it edits.

mod text;

use std::{
    cell::{Cell, RefCell},
    collections::BTreeSet,
    rc::Rc,
};

use mini_video_me_core::{
    Platform,
    i18n::Languages,
    keyboard::{KeyPress, record, record_global},
    themes::Themes,
};
use serde_json::{Map, Value, json};
use wasm_bindgen::{JsCast, prelude::*};
use wasm_bindgen_futures::spawn_local;
use web_sys::{
    Document, Element, Event, HtmlElement, HtmlInputElement, HtmlSelectElement,
    HtmlTemplateElement, KeyboardEvent,
};

use crate::native;

/// With fewer items than the defaults, the app fills these back up with the default ones.
const MINIMUM_SHAPES: usize = 2;
const MINIMUM_THEMES: usize = 1;

pub struct Settings {
    document: Document,
    platform: Platform,
    preferences: RefCell<Value>,
    /// Paths of the values that are different from the file.
    changed: RefCell<BTreeSet<String>>,
    is_recording: Cell<bool>,
}

type Outcome = Result<(), JsValue>;

impl Settings {
    pub fn open(document: Document, platform: Platform, preferences: Value) -> Outcome {
        let this = Rc::new(Self {
            document,
            platform,
            preferences: RefCell::new(preferences),
            changed: RefCell::default(),
            is_recording: Cell::default(),
        });

        this.listen()?;
        this.show_tab("look")?;
        this.fill()?;
        this.body()?.set_hidden(false);
        Ok(())
    }

    // The values.

    fn get(&self, path: &str) -> Value {
        let preferences = self.preferences.borrow();
        preferences.pointer(path).cloned().unwrap_or_default()
    }

    fn set(&self, path: &str, value: Value) -> Outcome {
        {
            let mut slot = &mut *self.preferences.borrow_mut();
            for key in path.split('/').skip(1) {
                if !slot.is_object() {
                    *slot = json!({});
                }
                slot = &mut slot[key];
            }
            *slot = value;
        }
        self.changed.borrow_mut().insert(path.to_owned());
        self.show_status("unsaved", false)
    }

    fn list(&self, path: &str) -> Vec<Value> {
        self.get(path).as_array().cloned().unwrap_or_default()
    }

    fn change_list(&self, path: &str, change: impl FnOnce(&mut Vec<Value>)) -> Outcome {
        let mut items = self.list(path);
        change(&mut items);
        self.set(path, items.into())
    }

    fn text(&self, key: &str) -> &'static str {
        text::text(key, self.get("/language").as_str().unwrap_or("default"))
    }

    // The page.

    fn body(&self) -> Result<HtmlElement, JsValue> {
        self.document.body().ok_or_else(|| "no body".into())
    }

    fn find<T: JsCast>(&self, selector: &str) -> Result<T, JsValue> {
        self.document
            .query_selector(selector)?
            .and_then(|it| it.dyn_into().ok())
            .ok_or_else(|| format!("no {selector}").into())
    }

    fn all<T: JsCast>(&self, selector: &str) -> Result<Vec<T>, JsValue> {
        all_in(self.document.query_selector_all(selector)?)
    }

    fn fill(&self) -> Outcome {
        self.fill_languages()?;
        self.fill_themes()?;
        self.fill_custom_themes()?;
        self.fill_shapes()?;

        for field in self.all::<HtmlInputElement>("input[data-path]")? {
            let value = self.get(&attribute(&field, "data-path"));
            if field.type_() == "checkbox" {
                let is_inverted = field.has_attribute("data-inverted");
                field.set_checked((value == true) != is_inverted);
            } else if is_shortcut(&field)? {
                field.set_read_only(true);
                field.set_value(&self.keys(value.as_str().unwrap_or_default()));
            } else {
                field.set_value(&plain(&value));
            }
        }
        self.translate()
    }

    fn translate(&self) -> Outcome {
        let language = self.get("/language");
        let code = match language.as_str() {
            Some("pt_br") => "pt-BR",
            Some("es") => "es",
            _ => "en",
        };
        if let Some(root) = self.document.document_element() {
            root.set_attribute("lang", code)?;
        }

        for element in self.all::<Element>("[data-text]")? {
            element.set_text_content(Some(self.text(&attribute(&element, "data-text"))));
        }
        for element in self.all::<Element>("[data-label]")? {
            element.set_attribute("aria-label", self.text(&attribute(&element, "data-label")))?;
        }
        for element in self.all::<Element>("[data-placeholder]")? {
            let text = self.text(&attribute(&element, "data-placeholder"));
            element.set_attribute("placeholder", text)?;
        }
        Ok(())
    }

    fn fill_languages(&self) -> Outcome {
        let languages = Languages::new(Some(&self.get("/customLanguages")));
        let select: HtmlSelectElement = self.find("#language")?;
        select.set_inner_html("");

        for (id, name) in languages.iter() {
            let option = self.document.create_element("option")?;
            option.set_attribute("value", id.as_str().unwrap_or_default())?;
            option.set_text_content(Some(&name));
            select.append_child(&option)?;
        }
        select.set_value(self.get("/language").as_str().unwrap_or("default"));
        Ok(())
    }

    fn fill_themes(&self) -> Outcome {
        let themes = Themes::new(Some(&self.get("/customThemes")));
        let current = self.get("/theme");
        let group: Element = self.find("#themes")?;
        group.set_attribute("aria-label", self.text("theme"))?;
        group.set_inner_html("");

        for (id, name) in themes.iter() {
            let id = id.as_str().unwrap_or_default();
            let field: HtmlInputElement = self.document.create_element("input")?.unchecked_into();
            field.set_type("radio");
            field.set_name("theme");
            field.set_value(id);
            field.set_checked(current == id);

            let circle: HtmlElement = self.document.create_element("i")?.unchecked_into();
            for (variable, value) in themes.css_variables(id, &Value::Null) {
                match variable {
                    "--border-color" => circle.style().set_property("background", &value)?,
                    "--border-width" => circle.style().set_property("--width", &value)?,
                    _ => {}
                }
            }
            let caption = self.document.create_element("span")?;
            caption.set_text_content(Some(&name));

            let label = self.document.create_element("label")?;
            label.append_child(&field)?;
            label.append_child(&circle)?;
            label.append_child(&caption)?;
            group.append_child(&label)?;
        }
        Ok(())
    }

    /// Copies the `<template>` once for each item.
    fn repeat(
        &self,
        template: &str,
        container: &str,
        items: usize,
    ) -> Result<Vec<Element>, JsValue> {
        let template: HtmlTemplateElement = self.find(template)?;
        let container: Element = self.find(container)?;
        container.set_inner_html("");

        for at in 0..items {
            let copy: Element = template
                .content()
                .first_element_child()
                .ok_or("empty template")?
                .clone_node_with_deep(true)?
                .unchecked_into();
            copy.set_attribute("data-at", &at.to_string())?;
            container.append_child(&copy)?;
        }
        all_in(container.query_selector_all(":scope > [data-at]")?)
    }

    fn fill_shapes(&self) -> Outcome {
        let shapes = self.list("/shapes");
        let rows = self.repeat("#shape", "#shapes", shapes.len())?;

        for (row, shape) in rows.iter().zip(&shapes) {
            let shape = plain(shape);
            child::<HtmlInputElement>(row, "input")?.set_value(&shape);
            child::<HtmlElement>(row, ".preview")?
                .style()
                .set_property("clip-path", &shape)?;
            child::<web_sys::HtmlButtonElement>(row, ".remove")?
                .set_disabled(shapes.len() <= MINIMUM_SHAPES);
        }
        self.translate()
    }

    fn fill_custom_themes(&self) -> Outcome {
        let themes = self.list("/customThemes");
        let groups = self.repeat("#custom-theme", "#custom-themes", themes.len())?;

        for (group, theme) in groups.iter().zip(&themes) {
            for field in all_in::<HtmlInputElement>(group.query_selector_all("[data-key]")?)? {
                field.set_value(&plain(&theme[attribute(&field, "data-key")]));
            }
            child::<HtmlElement>(group, ".preview")?
                .style()
                .set_property("background", &plain(&theme["borderColor"]))?;
            child::<web_sys::HtmlButtonElement>(group, ".remove")?
                .set_disabled(themes.len() <= MINIMUM_THEMES);
        }
        self.translate()
    }

    fn show_tab(&self, name: &str) -> Outcome {
        for tab in self.all::<HtmlElement>("[role=tab]")? {
            let is_current = attribute(&tab, "aria-controls") == name;
            tab.set_attribute("aria-selected", if is_current { "true" } else { "false" })?;
            tab.set_tab_index(if is_current { 0 } else { -1 });
        }
        for panel in self.all::<HtmlElement>("[role=tabpanel]")? {
            panel.set_hidden(panel.id() != name);
        }
        self.find::<Element>("form")?.set_scroll_top(0);
        Ok(())
    }

    fn show_status(&self, key: &str, is_wrong: bool) -> Outcome {
        self.show_message(self.text(key), is_wrong)
    }

    fn show_message(&self, message: &str, is_wrong: bool) -> Outcome {
        let status: HtmlElement = self.find("#status")?;
        status.set_text_content(Some(message));
        status.set_class_name(if is_wrong { "wrong" } else { "" });
        Ok(())
    }

    // What people do.

    fn listen(self: &Rc<Self>) -> Outcome {
        self.on("input", Self::on_input)?;
        self.on("click", Self::on_click)?;
        self.on("focusin", |it, event: Event| it.on_focus(&event, true))?;
        self.on("focusout", |it, event: Event| it.on_focus(&event, false))?;
        self.on("keydown", Self::on_key)?;
        self.on("submit", |it, event: Event| {
            event.prevent_default();
            it.save()
        })?;

        // The tray menu and the file itself change preferences too.
        let this = Rc::clone(self);
        let listener = Closure::<dyn FnMut()>::new(move || this.refresh());
        web_sys::window()
            .ok_or("no window")?
            .add_event_listener_with_callback("focus", listener.as_ref().unchecked_ref())?;
        listener.forget();
        Ok(())
    }

    fn on<E: JsCast + 'static>(
        self: &Rc<Self>,
        name: &str,
        handle: impl Fn(&Rc<Self>, E) -> Outcome + 'static,
    ) -> Outcome {
        let this = Rc::clone(self);
        let listener = Closure::<dyn FnMut(JsValue)>::new(move |event: JsValue| {
            if let Err(error) = handle(&this, event.unchecked_into()) {
                native::log_error(&error);
            }
        });
        self.document
            .add_event_listener_with_callback(name, listener.as_ref().unchecked_ref())?;
        listener.forget();
        Ok(())
    }

    fn refresh(self: &Rc<Self>) {
        let this = Rc::clone(self);
        spawn_local(async move {
            let Ok(preferences) = native::preferences().await else {
                return;
            };
            let is_same = *this.preferences.borrow() == preferences;
            if is_same || this.is_recording.get() || !this.changed.borrow().is_empty() {
                return;
            }
            this.preferences.replace(preferences);
            if let Err(error) = this.fill() {
                native::log_error(&error);
            }
        });
    }

    #[allow(clippy::needless_pass_by_value)] // What `on` hands over.
    fn on_input(self: &Rc<Self>, event: Event) -> Outcome {
        let Some(target) = event.target() else {
            return Ok(());
        };

        if let Some(select) = target.dyn_ref::<HtmlSelectElement>() {
            self.set("/language", select.value().into())?;
            self.translate()?;
            return self.show_status("unsaved", false);
        }
        let Some(field) = target.dyn_ref::<HtmlInputElement>() else {
            return Ok(());
        };
        field.set_class_name("");

        if field.name() == "theme" {
            return self.set("/theme", field.value().into());
        }

        let value = field.value();
        if let Some(group) = field.closest("[data-at]")? {
            let at: usize = attribute(&group, "data-at").parse().unwrap_or_default();
            let preview: HtmlElement = child(&group, ".preview")?;

            if group.closest("#shapes")?.is_some() {
                preview.style().set_property("clip-path", &value)?;
                return self.change_list("/shapes", |it| it[at] = value.into());
            }
            let key = attribute(field, "data-key");
            if key == "borderColor" {
                preview.style().set_property("background", &value)?;
            }
            self.change_list("/customThemes", |it| it[at][key] = value.into())?;
            return self.fill_themes();
        }

        let path = attribute(field, "data-path");
        match field.type_().as_str() {
            "checkbox" => {
                let is_inverted = field.has_attribute("data-inverted");
                self.set(&path, (field.checked() != is_inverted).into())
            }
            "number" => {
                let number = field.value_as_number();
                // Half typed numbers are left for `save` to point out.
                match number_value(number) {
                    Some(number) => self.set(&path, number),
                    None => self.show_status("unsaved", false),
                }
            }
            _ if value.trim().is_empty() && field.has_attribute("data-optional") => {
                self.set(&path, Value::Null)
            }
            _ => self.set(&path, value.into()),
        }
    }

    #[allow(clippy::needless_pass_by_value)]
    fn on_click(self: &Rc<Self>, event: Event) -> Outcome {
        let Some(button) = event
            .target()
            .and_then(|it| it.dyn_into::<Element>().ok())
            .and_then(|it| it.closest("button").ok().flatten())
        else {
            return Ok(());
        };

        if attribute(&button, "role") == "tab" {
            return self.show_tab(&attribute(&button, "aria-controls"));
        }

        if button.class_name() == "remove" {
            let group = button.closest("[data-at]")?.ok_or("not in a list")?;
            let at: usize = attribute(&group, "data-at").parse().unwrap_or_default();
            if group.closest("#shapes")?.is_some() {
                self.change_list("/shapes", |it| drop(it.remove(at)))?;
                return self.fill_shapes();
            }
            let removed = self.list("/customThemes").swap_remove(at);
            if removed["id"] == self.get("/theme") {
                self.set("/theme", "default".into())?;
            }
            self.change_list("/customThemes", |it| drop(it.remove(at)))?;
            self.fill_custom_themes()?;
            return self.fill_themes();
        }

        match button.id().as_str() {
            "save" => self.save(),
            "open-file" => {
                native::open_preferences_file();
                Ok(())
            }
            "reset" => {
                native::reset_preferences();
                Ok(())
            }
            "add-shape" => {
                self.change_list("/shapes", |it| {
                    it.push("inset(0 round 20%)".into());
                })?;
                self.fill_shapes()
            }
            "add-theme" => {
                let name = self.text("newTheme");
                self.change_list("/customThemes", |it| {
                    let is_free = |id: &String| !it.iter().any(|theme| theme["id"] == **id);
                    let id = (1..).map(|it| format!("custom-{it}")).find(is_free);
                    it.push(json!({
                        "id": id,
                        "displayName": name,
                        "textColor": "#fff",
                        "borderColor": "linear-gradient(to right, #988BC7, #FF79C6)",
                        "borderWidth": "5px",
                    }));
                })?;
                self.fill_custom_themes()?;
                self.fill_themes()
            }
            _ => Ok(()),
        }
    }

    // Shortcuts.

    fn on_focus(&self, event: &Event, is_focused: bool) -> Outcome {
        let field = event.target().and_then(|it| it.dyn_into().ok());
        let Some(field) = field.filter(|it| is_shortcut(it).unwrap_or(false)) else {
            return Ok(());
        };

        self.is_recording.set(is_focused);
        native::pause_shortcuts(is_focused);
        if is_focused {
            field.set_class_name("");
            field.set_value(self.text("pressKeys"));
        } else {
            let saved = self.get(&attribute(&field, "data-path"));
            field.set_value(&self.keys(saved.as_str().unwrap_or_default()));
        }
        Ok(())
    }

    #[allow(clippy::needless_pass_by_value)]
    fn on_key(self: &Rc<Self>, event: KeyboardEvent) -> Outcome {
        let target = event.target();
        let command = match self.platform {
            Platform::Mac => event.meta_key(),
            Platform::Other => event.ctrl_key(),
        };

        let field = target
            .as_ref()
            .and_then(|it| it.dyn_ref::<HtmlInputElement>());
        if let Some(field) = field
            && is_shortcut(field)?
        {
            let has_modifier = event.meta_key() || event.ctrl_key() || event.alt_key();
            if event.key() == "Tab" && !has_modifier {
                return Ok(());
            }
            event.prevent_default();
            if event.key() == "Escape" {
                return field.blur();
            }
            return self.record(field, &event);
        }

        if command && event.key().eq_ignore_ascii_case("s") {
            event.prevent_default();
            return self.save();
        }

        let tab = target
            .and_then(|it| it.dyn_into::<Element>().ok())
            .filter(|it| attribute(it, "role") == "tab");
        let next = match event.key().as_str() {
            "ArrowRight" => tab.and_then(|it| it.next_element_sibling()),
            "ArrowLeft" => tab.and_then(|it| it.previous_element_sibling()),
            _ => None,
        };
        if let Some(next) = next {
            self.show_tab(&attribute(&next, "aria-controls"))?;
            next.unchecked_into::<HtmlElement>().focus()?;
        }
        Ok(())
    }

    fn record(&self, field: &HtmlInputElement, event: &KeyboardEvent) -> Outcome {
        let press = KeyPress {
            key: event.key(),
            code: event.code(),
            meta: event.meta_key(),
            alt: event.alt_key(),
            control: event.ctrl_key(),
            shift: event.shift_key(),
        };
        let is_only_modifiers = record(&press, self.platform).is_none();
        if is_only_modifiers {
            return Ok(());
        }

        let is_global = field.closest("[data-shortcuts=global]")?.is_some();
        let keys = if is_global {
            record_global(&press, self.platform)
        } else {
            record(&press, self.platform)
        };
        let Some(keys) = keys else {
            return self.show_status("needsModifier", true);
        };

        // The two kinds may share keys, as in the original, but not two of the same kind.
        let group = field.closest("[data-shortcuts]")?.ok_or("no group")?;
        for other in all_in::<HtmlInputElement>(group.query_selector_all("input")?)? {
            let saved = self.get(&attribute(&other, "data-path"));
            let is_same = saved
                .as_str()
                .is_some_and(|it| self.keys(it) == self.keys(&keys));
            if is_same && other != *field {
                return self.show_status("taken", true);
            }
        }

        self.set(&attribute(field, "data-path"), keys.into())?;
        field.blur()
    }

    /// A shortcut as people read it: `⇧⌥⌘↑` on a Mac, `Shift+Alt+↑` elsewhere.
    fn keys(&self, accelerator: &str) -> String {
        let (parts, last) = match accelerator.strip_suffix('+') {
            Some(rest) => (rest.trim_end_matches('+'), Some("+")),
            None => (accelerator, None),
        };
        let is_mac = self.platform.is_mac();

        let names = parts
            .split('+')
            .filter(|it| !it.is_empty())
            .chain(last)
            .map(|part| {
                let part = part.trim();
                let name = match (part.to_lowercase().as_str(), is_mac) {
                    ("commandorcontrol" | "cmdorctrl" | "command" | "cmd" | "meta", true) => "⌘",
                    ("commandorcontrol" | "cmdorctrl" | "control" | "ctrl", false) => "Ctrl",
                    ("control" | "ctrl", true) => "⌃",
                    ("alt" | "option" | "optionoralt", true) => "⌥",
                    ("alt" | "option" | "optionoralt", false) => "Alt",
                    ("shift", true) => "⇧",
                    ("shift", false) => "Shift",
                    ("meta" | "super", false) => "Super",
                    ("up" | "arrowup", _) => "↑",
                    ("down" | "arrowdown", _) => "↓",
                    ("left" | "arrowleft", _) => "←",
                    ("right" | "arrowright", _) => "→",
                    ("space", _) => "Space",
                    ("backspace", _) => "Backspace",
                    _ if part.chars().count() == 1 => return part.to_uppercase(),
                    _ => part,
                };
                name.to_owned()
            });

        names
            .collect::<Vec<_>>()
            .join(if is_mac { " " } else { " + " })
    }

    // Saving.

    /// The first field with something the app could not use.
    fn find_mistake(&self) -> Result<Option<HtmlInputElement>, JsValue> {
        for field in self.all::<HtmlInputElement>("form input")? {
            let value = field.value();
            let is_optional = field.has_attribute("data-optional") && value.trim().is_empty();
            let property = attribute(&field, "data-css");
            let is_css = property.is_empty()
                || is_optional
                || web_sys::css::supports_with_value(&property, &value)?;
            // An empty number is valid for the browser, but not for the app.
            let is_number = field.type_() != "number" || !field.value_as_number().is_nan();

            if !field.check_validity() || !is_css || !is_number {
                return Ok(Some(field));
            }
        }
        Ok(None)
    }

    fn save(self: &Rc<Self>) -> Outcome {
        if let Some(field) = self.find_mistake()? {
            if let Some(panel) = field.closest("[role=tabpanel]")? {
                self.show_tab(&panel.id())?;
            }
            field.set_class_name("wrong");
            field.focus()?;
            return self.show_status("invalid", true);
        }

        let changes: Map<String, Value> = self
            .changed
            .take()
            .into_iter()
            .map(|path| {
                let value = self.get(&path);
                (path, value)
            })
            .collect();
        if changes.is_empty() {
            return Ok(());
        }

        let this = Rc::clone(self);
        spawn_local(async move {
            let shown = match native::save_preferences(&changes).await {
                Ok(()) => this.show_status("saved", false),
                Err(error) => {
                    this.changed
                        .borrow_mut()
                        .extend(changes.into_iter().map(|(path, _)| path));
                    this.show_message(&error.as_string().unwrap_or_default(), true)
                }
            };
            if let Err(error) = shown {
                native::log_error(&error);
            }
        });
        Ok(())
    }
}

fn attribute(element: &Element, name: &str) -> String {
    element.get_attribute(name).unwrap_or_default()
}

fn is_shortcut(field: &HtmlInputElement) -> Result<bool, JsValue> {
    Ok(field.closest("[data-shortcuts]")?.is_some())
}

fn child<T: JsCast>(parent: &Element, selector: &str) -> Result<T, JsValue> {
    parent
        .query_selector(selector)?
        .and_then(|it| it.dyn_into().ok())
        .ok_or_else(|| format!("no {selector}").into())
}

fn all_in<T: JsCast>(nodes: web_sys::NodeList) -> Result<Vec<T>, JsValue> {
    (0..nodes.length())
        .filter_map(|at| nodes.get(at))
        .map(|it| it.dyn_into().map_err(|_| "unexpected element".into()))
        .collect()
}

/// A preference as text: nothing for `null`, and no quotes around strings.
fn plain(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(it) => it.clone(),
        it => it.to_string(),
    }
}

/// Whole numbers are saved without a decimal point.
fn number_value(number: f64) -> Option<Value> {
    if number.fract() == 0.0 && number.abs() < 1e9 {
        #[allow(clippy::cast_possible_truncation)]
        return Some(json!(number as i64));
    }
    serde_json::Number::from_f64(number).map(Value::Number)
}
