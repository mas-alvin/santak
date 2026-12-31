#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(err) = santak_app_lib::run() {
        eprintln!("Santak startup error: {err}");
        std::process::exit(1);
    }
}
