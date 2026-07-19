mod components;
mod models;
mod storage;

use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        components::app::App {}
    }
}
