// Keeps a second console window from opening in Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    lapis_launcher_lib::run()
}
