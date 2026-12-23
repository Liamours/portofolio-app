//! Colours, sizes and small elements shared by every page.
use gpui::{prelude::*, *};

use crate::browser;

pub const INK: u32 = 0x121315;
pub const TEAL: u32 = 0x15554e;
pub const SOFT: u32 = 0x425052;
pub const LINE: u32 = 0xced6d3;
pub const PAPER: u32 = 0xf7f6f2;
pub const WHITE: u32 = 0xffffff;

/// Sizes that follow the window width, matching the breakpoint in `site.css`.
#[derive(Clone, Copy)]
pub struct Screen {
    pub width: f32,
    pub wide: bool,
}

impl Screen {
    pub fn new(window: &Window) -> Self {
        let width = f32::from(window.viewport_size().width);
        Self {
            width,
            wide: width > 760.,
        }
    }

    /// A value that grows with the window between two limits.
    pub fn scale(&self, low: f32, percent: f32, high: f32) -> Pixels {
        px((self.width * percent / 100.).clamp(low, high))
    }

    /// Distance from the window edge to the 1280 pixel content column.
    pub fn margin(&self) -> Pixels {
        self.scale(22., 6.4, 140.)
            .max(px((self.width - 1280.) / 2.))
    }

    pub fn content(&self) -> f32 {
        self.width - 2. * f32::from(self.margin())
    }

    /// Children sit side by side on a wide window and stack on a narrow one.
    pub fn row(&self) -> Div {
        let row = div().flex();
        if self.wide {
            row.items_start()
        } else {
            row.flex_col().gap(px(14.))
        }
    }

    /// A column of `row` that takes `percent` of a wide window.
    pub fn column(&self, percent: f32) -> Div {
        let column = div().min_w_0();
        if self.wide {
            column.w(relative(percent / 100.)).flex_none()
        } else {
            column.w_full()
        }
    }

    pub fn band(&self) -> Div {
        div()
            .w_full()
            .px(self.margin())
            .py(self.scale(56., 5.5, 88.))
            .border_t_1()
            .border_color(rgb(LINE))
    }
}

pub fn icon(name: &'static str, size: f32, color: u32) -> Svg {
    svg()
        .path(name)
        .size(px(size))
        .flex_none()
        .text_color(rgb(color))
}

pub fn picture(name: &str) -> Img {
    let file = match name.rsplit_once('.') {
        None => format!("images/{name}.webp"),
        Some((_, "png")) if !name.contains('/') => format!("images/{name}"),
        Some(_) => name.to_string(),
    };
    img(browser::asset(&file))
}

pub fn heading(text: impl Into<SharedString>, size: impl Into<AbsoluteLength>) -> Div {
    div()
        .text_size(size)
        .line_height(relative(1.1))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(INK))
        .child(text.into())
}

pub fn paragraph(text: impl Into<SharedString>, size: f32) -> Div {
    div()
        .text_size(px(size))
        .line_height(relative(1.5))
        .text_color(rgb(SOFT))
        .child(text.into())
}

pub fn label(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(TEAL))
        .child(text.into())
}

/// A clickable element that opens `url`.
pub fn link(id: impl Into<ElementId>, url: &str) -> Stateful<Div> {
    let url = url.to_string();
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(9.))
        .cursor_pointer()
        .hover(|style| style.underline())
        .on_click(move |_, _, _| browser::open(&url))
}

/// A pill-shaped button that opens `url`.
pub fn url_button(id: &'static str, url: &str, filled: bool) -> Stateful<Div> {
    let url = url.to_string();
    button(id, filled).on_click(move |_, _, _| browser::open(&url))
}

pub fn button(id: &'static str, filled: bool) -> Stateful<Div> {
    let button = div()
        .id(id)
        .flex()
        .items_center()
        .cursor_pointer()
        .h(px(49.))
        .px(px(20.))
        .gap(px(11.))
        .rounded_full()
        .text_size(px(16.))
        .font_weight(FontWeight::SEMIBOLD);
    if filled {
        button
            .bg(rgb(TEAL))
            .text_color(rgb(WHITE))
            .hover(|style| style.bg(rgb(0x093b35)))
    } else {
        button
            .border_1()
            .border_color(rgb(0xafbab7))
            .hover(|style| style.bg(rgb(0xeef4f1)))
    }
}
