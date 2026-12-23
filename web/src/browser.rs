//! Calls into `assets/app.js`, which owns links, history and the HTML version.
use gpui::SharedUri;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = portfolio)]
    pub fn open(url: &str);
    #[wasm_bindgen(js_namespace = portfolio)]
    pub fn visit(path: &str, title: &str);
    #[wasm_bindgen(js_namespace = portfolio)]
    pub fn ready();
    #[wasm_bindgen(js_namespace = portfolio)]
    fn origin() -> String;
}

pub fn asset(file: &str) -> SharedUri {
    format!("{}/assets/{file}", origin()).into()
}
