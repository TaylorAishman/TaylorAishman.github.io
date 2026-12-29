//! Keyboard layer for the site: section keys, key guide, command palette and theme switch.
//! The page reads and navigates fully without it.

use std::cell::{Cell, RefCell};

use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{
    Document, Element, Event, EventTarget, HtmlDialogElement, HtmlElement, HtmlInputElement,
    HtmlSelectElement, KeyboardEvent, MouseEvent, Window,
};

type Result<T = ()> = std::result::Result<T, JsValue>;

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Go(&'static str),
    Open(&'static str),
    NextTheme,
    ToggleReading,
    Palette,
}

struct Command {
    key: &'static str,
    name: &'static str,
    action: Action,
}

const fn command(key: &'static str, name: &'static str, action: Action) -> Command {
    Command { key, name, action }
}

/// One vocabulary: the guide and the palette both read this list, in this order.
static COMMANDS: [Command; 8] = [
    command("h", "home", Action::Go("home")),
    command("p", "projects", Action::Go("projects")),
    command("r", "resume", Action::Go("resume")),
    command("g", "open github", Action::Open("https://github.com/TaylorAishman")),
    command("l", "open linkedin", Action::Open("https://www.linkedin.com/in/tayloraishman/")),
    command("t", "next theme", Action::NextTheme),
    command("m", "mono reading", Action::ToggleReading),
    command("c", "commands", Action::Palette),
];

/// The small labyrinth from `favicon.svg`, on a grid of 16 cells.
const ICON: &str = "M0 1h1v5h-1zM0 9h1v5h-1zM0 6h3v1h-3zM0 8h3v1h-3zM0 14h7v1h-7zM0 0h15v1h-15zM2 3h1v3h-1zM2 9h1v3h-1zM2 12h5v1h-5zM2 2h11v1h-11zM4 5h1v5h-1zM4 10h3v1h-3zM4 4h7v1h-7zM6 11h1v1h-1zM6 6h3v3h-3zM8 9h1v1h-1zM8 13h1v1h-1zM8 10h3v1h-3zM8 12h5v1h-5zM8 14h7v1h-7zM10 5h1v1h-1zM10 9h1v1h-1zM10 6h3v1h-3zM10 8h3v1h-3zM12 3h1v3h-1zM12 9h1v3h-1zM14 1h1v13h-1z";

const GUIDE_DELAY_MS: i32 = 400;
const ECHO_MS: i32 = 4000;

struct App {
    window: Window,
    document: Document,
    root: HtmlElement,
    body: HtmlElement,
    mode: Element,
    place: Element,
    echo: Element,
    guide: HtmlElement,
    palette: HtmlDialogElement,
    input: HtmlInputElement,
    results: Element,
    theme: HtmlSelectElement,
    /// True between the leader key and the key that follows it.
    leader: Cell<bool>,
    guide_timer: Cell<i32>,
    echo_timer: Cell<i32>,
    shown: RefCell<Vec<&'static Command>>,
    selected: Cell<usize>,
}

#[wasm_bindgen(start)]
fn start() -> Result {
    let window = web_sys::window().ok_or("no window")?;
    let document = window.document().ok_or("no document")?;
    // The app lives as long as the page, so its listeners can borrow it for ever.
    let app: &'static App = Box::leak(Box::new(App {
        root: document.document_element().ok_or("no root")?.dyn_into()?,
        body: document.body().ok_or("no body")?,
        mode: find(&document, "#mode")?,
        place: find(&document, "#where")?,
        echo: find(&document, "#echo")?,
        guide: find(&document, "#guide")?,
        palette: find(&document, "#palette")?,
        input: find(&document, "#palette input")?,
        results: find(&document, "#results")?,
        theme: find(&document, "#cartridge")?,
        leader: Cell::new(false),
        guide_timer: Cell::new(0),
        echo_timer: Cell::new(0),
        shown: RefCell::default(),
        selected: Cell::new(0),
        window,
        document,
    }));
    app.start_theme();
    app.start_guide_and_tabs()?;
    app.start_palette()?;
    app.start_page()?;
    app.root.class_list().add_1("has-js")
}

impl App {
    fn run(&self, action: Action) -> Result {
        match action {
            Action::Go(id) => {
                self.window.location().set_hash(id)?;
                find::<Element>(&self.document, &format!("#{id}"))?.scroll_into_view();
            }
            Action::Open(url) => self.window.location().set_href(url)?,
            Action::NextTheme => {
                let next = (self.theme.selected_index() + 1) % self.theme.length() as i32;
                self.theme.set_selected_index(next);
                self.apply_theme();
            }
            Action::ToggleReading => {
                let data = self.body.dataset();
                if data.get("reading").is_some() {
                    data.delete("reading");
                } else {
                    data.set("reading", "mono")?;
                }
            }
            Action::Palette => self.open_palette()?,
        }
        Ok(())
    }

    // Theme

    fn start_theme(&'static self) {
        // The page head has already applied a saved theme. An unknown name falls back to the first.
        if let Some(name) = self.root.dataset().get("theme") {
            self.theme.set_value(&name);
        }
        if self.theme.selected_index() < 0 {
            self.theme.set_selected_index(0);
            self.apply_theme();
        }
        // On a first visit, this code can run before the style sheets load.
        let _ = self.draw_icon();
        on(&self.window, "load", |_| self.draw_icon()).ok();
        on(&self.theme, "change", |_| {
            self.apply_theme();
            Ok(())
        })
        .ok();
    }

    fn apply_theme(&self) {
        let name = self.theme.value();
        let _ = self.root.dataset().set("theme", &name);
        // Storage can be blocked. The theme then lasts for this visit only.
        if let Ok(Some(storage)) = self.window.local_storage() {
            let _ = storage.set_item("cartridge", &name);
        }
        let _ = self.draw_icon();
    }

    /// Draws the tab icon in the colors of the current theme.
    fn draw_icon(&self) -> Result {
        let style = self.window.get_computed_style(&self.root)?.ok_or("no style")?;
        let color = |name| -> Result<String> {
            let value = style.get_property_value(name)?;
            match value.trim() {
                "" => Err("no color".into()),
                value => Ok(value.replace('#', "%23")),
            }
        };
        let (bg, ink) = (color("--bg")?, color("--ink")?);
        let icon = format!(
            "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16' shape-rendering='crispEdges'>\
             <path fill='{bg}' d='M0 0h16v16H0z'/>\
             <path fill='{ink}' d='{ICON}'/></svg>"
        );
        find::<Element>(&self.document, "link[rel=icon]")?.set_attribute("href", &icon)
    }

    // Guide: space, then a key. It appears only after a pause.

    fn start_guide_and_tabs(&'static self) -> Result {
        let grid: Element = find(&self.guide, ".ph-guide__grid")?;
        for command in &COMMANDS {
            let item = self.document.create_element("button")?;
            item.set_attribute("type", "button")?;
            item.set_class_name("ph-guide__item");
            item.set_inner_html(&format!("{}{}", keycap(command.key), command.name));
            on(&item, "click", move |event| {
                self.close_guide()?;
                self.run(command.action)?;
                self.teach(&event, command.name, &format!("space {}", command.key))
            })?;
            grid.append_child(&item)?;
        }

        on(&find::<EventTarget>(&self.document, "#guide-btn")?, "click", |_| {
            if self.leader.get() { self.close_guide() } else { self.lead(0) }
        })?;
        on(&self.document, "pointerdown", |event| {
            let inside = target(&event)
                .is_some_and(|t| matches!(t.closest("#guide, #guide-btn"), Ok(Some(_))));
            if self.leader.get() && !inside { self.close_guide() } else { Ok(()) }
        })?;

        for (index, tab) in all(&self.document, ".ph-tab")?.into_iter().enumerate() {
            let name = COMMANDS[index].name;
            on(&tab, "click", move |event| self.teach(&event, name, &(index + 1).to_string()))?;
        }
        Ok(())
    }

    fn lead(&'static self, delay: i32) -> Result {
        self.leader.set(true);
        self.guide_timer.set(self.after(delay, || {
            self.guide.set_hidden(false);
            self.set_mode("command", "COMMAND")
        })?);
        Ok(())
    }

    fn close_guide(&self) -> Result {
        self.leader.set(false);
        self.window.clear_timeout_with_handle(self.guide_timer.get());
        self.guide.set_hidden(true);
        self.set_mode("normal", "BROWSE")
    }

    fn set_mode(&self, mode: &str, word: &str) -> Result {
        self.mode.set_text_content(Some(word));
        self.body.dataset().set("mode", mode)
    }

    /// After a command is run by pointer, names its key for a few seconds.
    fn teach(&'static self, event: &Event, name: &str, keys: &str) -> Result {
        // `detail` is the click count, which is 0 when the click came from the keyboard.
        if event.dyn_ref::<MouseEvent>().is_none_or(|e| e.detail() == 0) {
            return Ok(());
        }
        self.echo.set_text_content(Some(&format!("{name} · next time {keys}")));
        self.window.clear_timeout_with_handle(self.echo_timer.get());
        self.echo_timer.set(self.after(ECHO_MS, || {
            self.echo.set_text_content(None);
            Ok(())
        })?);
        Ok(())
    }

    // Palette: fixed order, filtered by substring, so the same query gives the same result.

    fn start_palette(&'static self) -> Result {
        on(&find::<EventTarget>(&self.document, "#palette-btn")?, "click", |_| {
            self.open_palette()
        })?;
        on(&self.input, "input", |_| {
            self.selected.set(0);
            self.draw_palette()
        })?;
        on(&self.palette, "click", |event| {
            // A click on the dialog itself, not on its contents, is a click outside the box.
            if target(&event).as_ref() == Some(self.palette.as_ref()) {
                self.palette.close();
            }
            let Some(item) = target(&event).and_then(|t| t.closest("[data-index]").ok().flatten())
            else {
                return Ok(());
            };
            let index = item.get_attribute("data-index").and_then(|i| i.parse().ok());
            index.map_or(Ok(()), |i| self.pick(i))
        })?;
        on(&self.palette, "keydown", |event| {
            let event: KeyboardEvent = event.unchecked_into();
            let selected = self.selected.get();
            let last = self.shown.borrow().len().saturating_sub(1);
            match event.key().as_str() {
                "ArrowDown" => self.selected.set((selected + 1).min(last)),
                "ArrowUp" => self.selected.set(selected.saturating_sub(1)),
                "Enter" => {
                    event.prevent_default();
                    return self.pick(selected);
                }
                _ => return Ok(()),
            }
            event.prevent_default();
            self.draw_palette()
        })
    }

    fn open_palette(&self) -> Result {
        self.close_guide()?;
        if self.palette.open() {
            return Ok(());
        }
        self.input.set_value("");
        self.selected.set(0);
        self.draw_palette()?;
        self.palette.show_modal()?;
        self.input.focus()
    }

    fn draw_palette(&self) -> Result {
        let query = self.input.value().trim().to_lowercase();
        let mut shown = Vec::new();
        let mut html = String::new();
        for command in COMMANDS.iter().filter(|c| c.action != Action::Palette) {
            let Some(from) = command.name.find(&query) else { continue };
            // Only text from COMMANDS reaches the markup, never the query.
            let (before, rest) = command.name.split_at(from);
            let (matched, after) = rest.split_at(query.len());
            let index = shown.len();
            html += &format!(
                "<li class=\"ph-menu__item\" id=\"cmd-{index}\" data-index=\"{index}\" role=\"option\" \
                 aria-selected=\"{}\">{before}<mark>{matched}</mark>{after}<span class=\"ph-menu__meta\">\
                 <span class=\"ph-keys\">{}{}</span></span></li>",
                index == self.selected.get(),
                keycap("space"),
                keycap(command.key),
            );
            shown.push(command);
        }
        if shown.is_empty() {
            html = "<li class=\"ph-menu__item\" role=\"option\" aria-disabled=\"true\">\
                    There is no such command.</li>"
                .into();
            self.input.remove_attribute("aria-activedescendant")?;
        } else {
            let id = format!("cmd-{}", self.selected.get());
            self.input.set_attribute("aria-activedescendant", &id)?;
        }
        self.results.set_inner_html(&html);
        self.shown.replace(shown);
        Ok(())
    }

    fn pick(&self, index: usize) -> Result {
        let Some(command) = self.shown.borrow().get(index).copied() else { return Ok(()) };
        self.palette.close();
        self.run(command.action)
    }

    // Page: keys and current section

    fn start_page(&'static self) -> Result {
        on(&self.document, "keydown", |event| self.key(event.unchecked_ref()))?;
        on(&self.window, "scroll", |_| self.locate())?;
        on(&self.window, "resize", |_| self.locate())?;
        self.locate()
    }

    fn key(&'static self, event: &KeyboardEvent) -> Result {
        if self.palette.open() {
            return Ok(());
        }
        let key = event.key();
        if event.ctrl_key() && key == "k" {
            event.prevent_default();
            return self.open_palette();
        }
        if event.ctrl_key() || event.meta_key() || event.alt_key() {
            return Ok(());
        }
        let within =
            |selector| target(event).is_some_and(|t| matches!(t.closest(selector), Ok(Some(_))));
        if self.leader.get() {
            if key == "Escape" {
                return self.close_guide();
            }
            if let Some(command) = COMMANDS.iter().find(|c| c.key == key) {
                event.prevent_default();
                self.close_guide()?;
                return self.run(command.action);
            }
            if key == " " && !within("#guide") {
                event.prevent_default();
                return if event.repeat() { Ok(()) } else { self.close_guide() };
            }
            return Ok(());
        }
        if within("input, select, button") {
            return Ok(());
        }
        match key.as_str() {
            " " if !event.shift_key() => {
                event.prevent_default();
                if event.repeat() { Ok(()) } else { self.lead(GUIDE_DELAY_MS) }
            }
            ":" => {
                event.prevent_default();
                self.open_palette()
            }
            "1" => self.run(COMMANDS[0].action),
            "2" => self.run(COMMANDS[1].action),
            "3" => self.run(COMMANDS[2].action),
            _ => Ok(()),
        }
    }

    /// Marks the last section whose top has passed the upper third of the window.
    fn locate(&self) -> Result {
        let height = self.window.inner_height()?.as_f64().unwrap_or_default();
        let at_end = height + self.window.scroll_y()? >= f64::from(self.root.scroll_height()) - 2.0;
        let sections = all(&self.document, "main > section")?;
        let current = if at_end {
            sections.last()
        } else {
            let passed = |s: &&Element| s.get_bounding_client_rect().top() < height / 3.0;
            sections.iter().rfind(passed).or(sections.first())
        };
        let id = current.ok_or("no sections")?.id();
        self.place.set_text_content(Some(&id));
        for tab in all(&self.document, ".ph-tab")? {
            if tab.get_attribute("href").is_some_and(|href| href[1..] == id) {
                tab.set_attribute("aria-current", "true")?;
            } else {
                tab.remove_attribute("aria-current")?;
            }
        }
        Ok(())
    }

    fn after(&self, delay: i32, action: impl FnOnce() -> Result + 'static) -> Result<i32> {
        let callback = Closure::once_into_js(action);
        self.window
            .set_timeout_with_callback_and_timeout_and_arguments_0(callback.unchecked_ref(), delay)
    }
}

fn keycap(key: &str) -> String {
    format!("<kbd class=\"ph-key\">{key}</kbd>")
}

fn find<T: JsCast>(scope: &web_sys::Node, selector: &str) -> Result<T> {
    let found = match scope.dyn_ref::<Document>() {
        Some(document) => document.query_selector(selector)?,
        None => scope.unchecked_ref::<Element>().query_selector(selector)?,
    };
    let element = found.ok_or_else(|| JsValue::from(format!("no element matches {selector}")))?;
    Ok(element.dyn_into()?)
}

fn all(document: &Document, selector: &str) -> Result<Vec<Element>> {
    let nodes = document.query_selector_all(selector)?;
    Ok((0..nodes.length()).filter_map(|i| nodes.item(i)?.dyn_into().ok()).collect())
}

fn target(event: &Event) -> Option<Element> {
    event.target()?.dyn_into().ok()
}

/// Adds a listener for the life of the page. An error it returns is thrown to the console.
fn on(target: &EventTarget, kind: &str, handler: impl Fn(Event) -> Result + 'static) -> Result {
    let handler = Closure::<dyn Fn(Event) -> Result>::new(handler).into_js_value();
    target.add_event_listener_with_callback(kind, handler.unchecked_ref())
}
