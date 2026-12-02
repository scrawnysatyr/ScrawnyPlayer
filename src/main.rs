#![windows_subsystem = "windows"]

mod lyrics;
mod model;
mod player;
mod scanner;
mod ui;

fn main() {
    dioxus::launch(ui::App);
}
