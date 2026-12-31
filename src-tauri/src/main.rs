#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use santak_core::services::ipc::{default_ipc_socket_path, try_forward_deep_link};

fn main() {
    if let Some(arg_url) = std::env::args().nth(1)
        && let Ok(rt) = tokio::runtime::Runtime::new()
    {
        let sock = default_ipc_socket_path();
        if rt.block_on(try_forward_deep_link(&sock, &arg_url)).unwrap_or(false) {
            return;
        }
    }

    if let Err(err) = santak_app_lib::run() {
        eprintln!("Santak startup error: {err}");
        std::process::exit(1);
    }
}
