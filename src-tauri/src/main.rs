#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if tokenbar_lib::run_statusline_capture_if_requested() {
        return;
    }
    tokenbar_lib::run()
}
