//! The page. It turns DOM events into calls to [`Renderer`], carries out the effects it answers
//! with, and draws the resulting [`View`].

mod camera;
mod native;
mod settings;

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use mini_video_me_core::{Effect, Platform, Renderer, Session, View, keyboard::KeyPress};
use serde_json::Value;
use wasm_bindgen::{JsCast, prelude::*};
use wasm_bindgen_futures::spawn_local;
use web_sys::{
    Document, Element, HtmlElement, HtmlVideoElement, KeyboardEvent, MouseEvent, Window,
};

use crate::settings::Settings;

#[wasm_bindgen(start)]
fn start() {
    spawn_local(async {
        let opened = match native::preferences().await {
            Ok(preferences) => open(preferences),
            Err(error) => Err(error),
        };
        if let Err(error) = opened {
            native::log_error(&error);
        }
    });
}

fn open(preferences: Value) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let document = window.document().ok_or("no document")?;
    // The page runs in a webview, so the platform is only known at run time.
    let platform = match window.navigator().platform()?.starts_with("Mac") {
        true => Platform::Mac,
        false => Platform::Other,
    };

    let page = document.body().and_then(|it| it.get_attribute("data-page"));
    match page.as_deref() {
        Some("settings") => Settings::open(document, platform, preferences),
        _ => Page::open(window, document, platform, &preferences),
    }
}

struct Page {
    window: Window,
    document: Document,
    renderer: RefCell<Renderer>,
    drawn: RefCell<Option<View>>,
    video: RefCell<Option<HtmlVideoElement>>,
    search: Cell<Option<i32>>,
    cursor: Cell<Option<i32>>,
}

impl Page {
    fn open(
        window: Window,
        document: Document,
        platform: Platform,
        preferences: &Value,
    ) -> Result<(), JsValue> {
        let (renderer, effects) = Renderer::new(preferences, platform);

        let page = Rc::new(Self {
            window,
            document,
            renderer: RefCell::new(renderer),
            drawn: RefCell::default(),
            video: RefCell::default(),
            search: Cell::default(),
            cursor: Cell::default(),
        });

        page.listen()?;
        page.run(effects);
        Ok(())
    }

    /// Changes the state, draws it and carries out what follows from it.
    fn update(self: &Rc<Self>, change: impl FnOnce(&mut Renderer) -> Vec<Effect>) {
        let effects = change(&mut self.renderer.borrow_mut());
        self.run(effects);
    }

    fn run(self: &Rc<Self>, effects: Vec<Effect>) {
        if let Err(error) = self.draw() {
            native::log_error(&error);
        }

        for effect in effects {
            self.carry_out(effect);
        }
    }

    fn carry_out(self: &Rc<Self>, effect: Effect) {
        match effect {
            Effect::Open(session) => self.update(|it| it.open(session)),

            Effect::ListCameras(reason) => {
                let page = Rc::clone(self);
                spawn_local(async move {
                    let cameras = camera::list(&page.window).await.unwrap_or_default();
                    page.update(|it| it.on_cameras(cameras, reason));
                });
            }

            Effect::OpenCamera { id, reason } => {
                let page = Rc::clone(self);
                let size = self.renderer.borrow().capture_size;
                spawn_local(async move {
                    match camera::open(&page.window, id.as_deref(), size).await {
                        Ok(stream) => {
                            let (has_video, effects) = page.renderer.borrow_mut().on_stream(reason);
                            let video = page.video.borrow().clone();
                            match video.filter(|_| has_video) {
                                Some(video) => camera::show(&video, &stream),
                                None => camera::close(&stream),
                            }
                            page.run(effects);
                        }
                        Err(error) => {
                            let is_not_found = camera::is_not_found(&error);
                            page.update(|it| it.on_stream_error(reason, is_not_found));
                        }
                    }
                });
            }

            Effect::StartSearching(session) => self.search(session),
            Effect::StopSearching => self.stop(&self.search),

            Effect::GiveUpLater(session) => {
                self.later(3000, move |page| {
                    page.update(|it| {
                        it.on_not_found(&session);
                        Vec::new()
                    });
                });
            }

            Effect::HideCursorLater => {
                self.stop(&self.cursor);
                self.cursor.set(self.later(1000, |page| {
                    page.update(|it| {
                        it.on_mouse_idle();
                        Vec::new()
                    });
                }));
            }

            Effect::SendActiveCamera(id) => native::send_active_camera(&id),
            Effect::SendCameras(cameras) => native::send_cameras(&cameras),
            Effect::ToggleWindowSize => native::toggle_window_size(),
            Effect::OpenPreferences => native::open_preferences(),
        }
    }

    fn search(self: &Rc<Self>, session: Session) {
        self.stop(&self.search);

        let page = Rc::downgrade(self);
        let tick = Closure::<dyn FnMut()>::new(move || {
            if let Some(page) = page.upgrade() {
                page.update(|it| it.on_search_tick(session.clone()));
            }
        });
        let timer = self
            .window
            .set_interval_with_callback_and_timeout_and_arguments_0(
                tick.as_ref().unchecked_ref(),
                1000,
            );

        // Dropping the closure from inside its own call is not allowed, and there is at most one
        // search per camera lost, so it is left to the page.
        tick.forget();
        self.search.set(timer.ok());
    }

    fn later(self: &Rc<Self>, delay: i32, then: impl FnOnce(&Rc<Self>) + 'static) -> Option<i32> {
        let page = Rc::clone(self);
        let callback = Closure::once_into_js(move || then(&page));

        self.window
            .set_timeout_with_callback_and_timeout_and_arguments_0(callback.unchecked_ref(), delay)
            .ok()
    }

    /// Browsers number timeouts and intervals together, so this stops either.
    fn stop(&self, timer: &Cell<Option<i32>>) {
        if let Some(timer) = timer.take() {
            self.window.clear_interval_with_handle(timer);
        }
    }

    fn listen(self: &Rc<Self>) -> Result<(), JsValue> {
        self.on("keydown", |page, event: KeyboardEvent| {
            let key = KeyPress {
                key: event.key(),
                code: event.code(),
                meta: event.meta_key(),
                alt: event.alt_key(),
                control: event.ctrl_key(),
                shift: event.shift_key(),
            };
            let effects = page.renderer.borrow_mut().on_key(&key);
            if let Some(effects) = effects {
                // Keys nobody handles make macOS beep.
                event.prevent_default();
                page.run(effects);
            }
        })?;

        // Stands for `-webkit-app-region: drag`, which only Electron has. Moving the window eats
        // the events that make up a `dblclick`, so the second press counts as one.
        self.on("mousedown", |page, event: MouseEvent| {
            match event.detail() {
                _ if event.button() != 0 => {}
                2 => page.update(|it| it.on_double_click()),
                _ => native::start_dragging(),
            }
        })?;

        self.on("mousemove", |page, _: MouseEvent| {
            page.update(Renderer::on_mouse_move);
        })?;
        self.on("contextmenu", |_, event: MouseEvent| {
            event.prevent_default()
        })?;

        if let Some(devices) = camera::devices(&self.window) {
            let page = Rc::clone(self);
            let changed = Closure::<dyn FnMut()>::new(move || {
                page.update(Renderer::on_devices_changed);
            });
            devices.set_ondevicechange(Some(changed.as_ref().unchecked_ref()));
            changed.forget();
        }

        let page = Rc::clone(self);
        native::on_list_cameras(move |_| page.update(|it| it.send_cameras()));
        let page = Rc::clone(self);
        native::on_use_camera(move |id| {
            page.update(|it| it.use_camera(id.as_str().unwrap_or_default().to_owned()));
        });
        let page = Rc::clone(self);
        native::on_set_theme(move |id| {
            page.update(|it| {
                it.set_theme(&id);
                Vec::new()
            });
        });
        let page = Rc::clone(self);
        native::on_set_language(move |id| {
            page.update(|it| {
                it.set_language(&id);
                Vec::new()
            });
        });

        Ok(())
    }

    fn on<E: JsCast + 'static>(
        self: &Rc<Self>,
        name: &str,
        handle: impl Fn(&Rc<Self>, E) + 'static,
    ) -> Result<(), JsValue> {
        let page = Rc::clone(self);
        let listener = Closure::<dyn FnMut(JsValue)>::new(move |event: JsValue| {
            handle(&page, event.unchecked_into());
        });
        self.window
            .add_event_listener_with_callback(name, listener.as_ref().unchecked_ref())?;
        // The page listens for as long as it is open.
        listener.forget();
        Ok(())
    }

    fn draw(&self) -> Result<(), JsValue> {
        let view = self.renderer.borrow().view();
        let mut drawn = self.drawn.borrow_mut();
        if drawn.as_ref() == Some(&view) {
            return Ok(());
        }

        let root: HtmlElement = self
            .document
            .document_element()
            .ok_or("no root")?
            .unchecked_into();
        for (name, value) in &view.variables {
            root.style().set_property(name, value)?;
        }
        if let Some(body) = self.document.body() {
            body.style().set_property("cursor", view.cursor)?;
        }

        let app = self.document.query_selector("app")?.ok_or("no <app>")?;
        let element = |view: &View| view.video.as_ref().map(|it| it.element);
        let is_same_video = drawn
            .as_ref()
            .is_some_and(|it| element(it) == element(&view));

        match (&view.video, &view.message) {
            (Some(state), _) => {
                if !is_same_video {
                    let video = self.add_video(&app)?;
                    self.video.replace(Some(video));
                }
                if let Some(video) = &*self.video.borrow() {
                    video.style().set_property("transform", &state.transform)?;
                }
                if state.is_framed
                    && let Some(wrapper) = app.first_element_child()
                {
                    wrapper.set_class_name("has-border has-clip-path");
                }
            }
            (None, message) => {
                if let Some(video) = self.video.take() {
                    camera::clear(&video);
                }
                let title = self.document.create_element("h3")?;
                title.set_text_content(message.as_deref());
                let wrapper = self.document.create_element("div")?;
                wrapper.set_class_name("message-wrapper");
                wrapper.append_child(&title)?;
                app.replace_children_with_node_1(&wrapper);
            }
        }

        *drawn = Some(view);
        Ok(())
    }

    /// `<div id="wrapper"><div class="video-wrapper"><video id="video"></div></div>`
    fn add_video(&self, app: &Element) -> Result<HtmlVideoElement, JsValue> {
        let video: HtmlVideoElement = self.document.create_element("video")?.unchecked_into();
        video.set_id("video");
        video.set_autoplay(true);
        video.set_muted(true);
        // Without it WebKit may refuse to play outside of full screen.
        video.set_attribute("playsinline", "")?;

        let inner = self.document.create_element("div")?;
        inner.set_class_name("video-wrapper");
        inner.append_child(&video)?;
        let wrapper = self.document.create_element("div")?;
        wrapper.set_id("wrapper");
        wrapper.append_child(&inner)?;
        app.replace_children_with_node_1(&wrapper);

        Ok(video)
    }
}
