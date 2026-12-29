mod app;
mod components;
mod game;
mod link;
mod online;
mod storage;
mod theme;
mod utils;

use app::App;
use yew::Renderer;

fn main() {
    wasm_logger::init(wasm_logger::Config::default());
    Renderer::<App>::new().render();
}
