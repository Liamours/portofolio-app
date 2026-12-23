use anyhow::Result;
use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let bytes: &[u8] = match path {
            "arrow" => include_bytes!("../icons/arrow.svg"),
            "download" => include_bytes!("../icons/download.svg"),
            "github" => include_bytes!("../icons/github.svg"),
            "pin" => include_bytes!("../icons/pin.svg"),
            _ => return Ok(None),
        };
        Ok(Some(bytes.into()))
    }

    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

pub fn fonts() -> Vec<Cow<'static, [u8]>> {
    vec![
        include_bytes!("../fonts/IBMPlexSans-Regular.ttf")
            .as_slice()
            .into(),
        include_bytes!("../fonts/IBMPlexSans-SemiBold.ttf")
            .as_slice()
            .into(),
        include_bytes!("../fonts/IBMPlexSans-Bold.ttf")
            .as_slice()
            .into(),
    ]
}
