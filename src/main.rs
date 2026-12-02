#![windows_subsystem = "windows"]

mod lyrics;
mod model;
mod player;
mod scanner;
mod ui;

fn main() {
    #[cfg(windows)]
    if std::env::var_os("WGPU_BACKEND").is_none() {
        // Avoid Vulkan driver access violations (0xC0000005) on some Windows GPUs.
        unsafe {
            std::env::set_var("WGPU_BACKEND", "dx12");
        }
    }
    dioxus::launch(ui::App);
}
