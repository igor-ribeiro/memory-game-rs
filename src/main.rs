mod app;
mod components;
mod effects;
mod game;
mod link;
mod online;
mod storage;
mod text;
mod theme;

use app::App;
use yew::Renderer;

fn main() {
    wasm_logger::init(wasm_logger::Config::default());
    Renderer::<App>::new().render();
}
