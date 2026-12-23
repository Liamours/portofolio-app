//! The portfolio website drawn with GPUI on one browser canvas.
#![cfg(target_family = "wasm")]

mod assets;
mod browser;
mod content;
mod home;
mod project;
mod ui;

use content::Content;
use gpui::{prelude::*, *};
use gpui_platform_web::WebPlatform;
use std::{cell::RefCell, rc::Rc, sync::Arc};
use ui::*;
use wasm_bindgen::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Research,
    Engineering,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Research => "Research",
            Kind::Engineering => "Engineering",
        }
    }
}

/// Position of each part of the homepage in `Portfolio::home`.
#[derive(Clone, Copy)]
pub enum Section {
    Top,
    Work,
    Research,
    Experience,
    Awards,
    Contact,
}

impl Section {
    fn from_id(id: &str) -> Self {
        match id {
            "work" => Section::Work,
            "research" => Section::Research,
            "experience" | "skills" => Section::Experience,
            "awards" => Section::Awards,
            "contact" => Section::Contact,
            _ => Section::Top,
        }
    }
}

fn project_path(id: &str) -> String {
    format!("/projects/{id}/")
}

/// The open page, with the index of its project.
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Home,
    Work(usize),
    Archive(usize),
}

pub struct Portfolio {
    content: Content,
    page: Page,
    more_projects: bool,
    certifications: bool,
    filter: Option<Kind>,
    scroll: ScrollHandle,
    focus: FocusHandle,
}

impl Portfolio {
    fn show(&mut self, path: &str, section: &str, cx: &mut Context<Self>) {
        let content = &self.content;
        let id = path.trim_start_matches("/projects/").trim_end_matches('/');
        let work = content.work.iter().position(|work| work.id == id);
        let archive = content.archive.iter().position(|project| project.id == id);
        self.page = work
            .map(Page::Work)
            .or(archive.map(Page::Archive))
            .unwrap_or(Page::Home);
        self.scroll_to(Section::from_id(section));
        cx.notify();
    }

    /// Opens a page of the site and adds it to the browser history.
    fn go(&mut self, path: &str, cx: &mut Context<Self>) {
        self.show(path, "", cx);
        let name = "M. Rifqi Dzaky Azhad";
        let title = match self.page {
            Page::Home => format!("{name} | {}", self.content.focus),
            Page::Work(index) => format!("{} | {name}", self.content.work[index].title),
            Page::Archive(index) => format!("{} | {name}", self.content.archive[index].title),
        };
        browser::visit(path, &title);
    }

    fn scroll_to(&self, section: Section) {
        self.scroll.scroll_to_top_of_item(section as usize);
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let page = window.viewport_size().height * 0.85;
        let step = match event.keystroke.key.as_str() {
            "down" => px(60.),
            "up" => px(-60.),
            "pagedown" => page,
            "pageup" => -page,
            "space" if event.keystroke.modifiers.shift => -page,
            "space" => page,
            "home" => -self.scroll.max_offset().y,
            "end" => self.scroll.max_offset().y,
            _ => return,
        };
        let mut offset = self.scroll.offset();
        offset.y = (offset.y - step).clamp(-self.scroll.max_offset().y, px(0.));
        self.scroll.set_offset(offset);
        cx.notify();
    }

    fn header(&self, screen: Screen, cx: &mut Context<Self>) -> impl IntoElement {
        let menu = [
            ("Work", Section::Work),
            ("Research", Section::Research),
            ("Experience", Section::Experience),
            ("Awards", Section::Awards),
            ("Get in touch", Section::Contact),
        ]
        .map(|(name, section)| {
            let contact = matches!(section, Section::Contact);
            div()
                .id(name)
                .cursor_pointer()
                .hover(|style| style.text_color(rgb(TEAL)).underline())
                .when(contact, |d| d.text_color(rgb(TEAL)))
                .child(if contact && !screen.wide {
                    "Contact"
                } else {
                    name
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.page != Page::Home {
                        this.go("/", cx);
                    }
                    this.scroll_to(section);
                    cx.notify();
                }))
        });
        div()
            .flex_none()
            .w_full()
            .px(screen.margin())
            .py(px(if screen.wide { 22. } else { 14. }))
            .flex()
            .when(!screen.wide, |d| d.flex_col().gap(px(12.)))
            .justify_between()
            .border_b_1()
            .border_color(rgb(LINE))
            .font_weight(FontWeight::SEMIBOLD)
            .child(
                div()
                    .id("logo")
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .cursor_pointer()
                    .text_size(px(20.))
                    .font_weight(FontWeight::BOLD)
                    .child(picture("logo.svg").size(px(30.)))
                    .child("M. Rifqi Dzaky Azhad")
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.page != Page::Home {
                            this.go("/", cx);
                        }
                        this.scroll_to(Section::Top);
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .map(|d| {
                        if screen.wide {
                            d.gap(screen.scale(18., 2.8, 44.))
                        } else {
                            d.justify_between()
                        }
                    })
                    .text_size(px(if screen.wide { 16. } else { 14. }))
                    .children(menu),
            )
    }
}

impl Render for Portfolio {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let screen = Screen::new(window);
        let sections = match self.page {
            Page::Home => self.home(screen, cx),
            Page::Work(index) => self.project(index, screen, cx),
            Page::Archive(index) => self.archive(index, screen, cx),
        };
        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(WHITE))
            .font_family("IBM Plex Sans")
            .text_size(px(16.))
            .text_color(rgb(INK))
            .child(self.header(screen, cx))
            .child(
                div()
                    .id("page")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .children(sections),
            )
    }
}

thread_local! {
    // Dropping the handle ends the app, so it stays here while the page is open.
    static APP: RefCell<Option<ApplicationHandle>> = const { RefCell::new(None) };
    static PAGE: RefCell<Option<Entity<Portfolio>>> = const { RefCell::new(None) };
}

/// Draws the page at `path`, scrolled to `section`.
#[wasm_bindgen]
pub fn run(path: String, section: String) {
    let platform = Rc::new(WebPlatform::new(false));
    let http = Arc::new(platform.fetch_http_client());
    let handle = Application::with_platform(platform)
        .with_http_client(http)
        .with_assets(assets::Assets)
        .run_embedded(move |cx| {
            cx.text_system()
                .add_fonts(assets::fonts())
                .expect("the bundled fonts load");
            cx.open_window(WindowOptions::default(), move |window, cx| {
                let page = cx.new(|cx| Portfolio {
                    content: Content::load(),
                    page: Page::Home,
                    more_projects: false,
                    certifications: false,
                    filter: None,
                    scroll: ScrollHandle::new(),
                    focus: cx.focus_handle(),
                });
                page.update(cx, |page, cx| {
                    page.show(&path, &section, cx);
                    window.focus(&page.focus, cx);
                });
                PAGE.set(Some(page.clone()));
                window.on_next_frame(|window, _| window.on_next_frame(|_, _| browser::ready()));
                page
            })
            .detach_and_log_err(cx);
        });
    APP.set(Some(handle));
}

/// Follows the browser's back and forward buttons.
#[wasm_bindgen]
pub fn navigate(path: String) {
    APP.with_borrow(|app| {
        let (Some(app), Some(page)) = (app, PAGE.with_borrow(Clone::clone)) else {
            return;
        };
        app.update(|cx| page.update(cx, |page, cx| page.show(&path, "", cx)));
    });
}
