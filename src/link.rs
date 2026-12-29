//! The address of a room: `#K7P4` after the page's own.

use js_sys::{Promise, Reflect};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

pub const CODE_LENGTH: usize = 4;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = location, js_name = toString)]
    fn address() -> String;
    #[wasm_bindgen(js_namespace = location, js_name = reload)]
    pub fn reload();
    #[wasm_bindgen(js_namespace = history, js_name = replaceState)]
    fn replace_state(state: &JsValue, unused: &str, address: &str);
    #[wasm_bindgen(js_namespace = ["navigator", "clipboard"], js_name = writeText, catch)]
    fn write_text(text: &str) -> Result<Promise, JsValue>;
    #[wasm_bindgen(js_namespace = navigator, js_name = share, catch)]
    fn js_share(data: &JsValue) -> Result<Promise, JsValue>;
}

/// As people type it: "k7 p4" is "K7P4".
pub fn read_code(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphanumeric)
        .take(CODE_LENGTH)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

pub fn code_in_address() -> Option<String> {
    let address = address();
    let code = read_code(address.split_once('#')?.1);
    (code.len() == CODE_LENGTH).then_some(code)
}

pub fn room_link(code: &str) -> String {
    let address = address();
    let page = address.split('#').next().unwrap_or_default();
    match code {
        "" => page.to_string(),
        code => format!("{page}#{code}"),
    }
}

/// So that a reload comes back to the room. Empty: no room.
pub fn set_address(code: &str) {
    replace_state(&JsValue::NULL, "", &room_link(code));
}

/// `false`: the browser did not let it.
pub async fn copy(text: &str) -> bool {
    match write_text(text) {
        Ok(done) => JsFuture::from(done).await.is_ok(),
        Err(_) => false,
    }
}

pub fn can_share() -> bool {
    Reflect::get(&js_sys::global(), &"navigator".into())
        .and_then(|navigator| Reflect::has(&navigator, &"share".into()))
        .unwrap_or(false)
}

/// Opens the device's own list of apps. Closing it is fine too.
pub async fn share(link: &str, title: &str) {
    let data = js_sys::Object::new();
    let _ = Reflect::set(&data, &"title".into(), &title.into());
    let _ = Reflect::set(&data, &"url".into(), &link.into());
    if let Ok(done) = js_share(&data) {
        let _ = JsFuture::from(done).await;
    }
}

#[cfg(test)]
mod tests {
    use super::read_code;

    #[test]
    fn reads_codes_as_people_type_them() {
        assert_eq!(read_code("k7 p4"), "K7P4");
        assert_eq!(read_code(" K7-P4X"), "K7P4");
        assert_eq!(read_code(""), "");
    }
}
