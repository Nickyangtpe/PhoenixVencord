//! Windows-subsystem entry point for the auto-inject shim installed as
//! `%LOCALAPPDATA%\Discord\Discord.exe`, every `phoenix-*\Discord.exe`, and
//! every `app-*\updater_launcher.exe`.

#![windows_subsystem = "windows"]

use std::path::Path;

fn main() {
    // Keep the marker bytes referenced so the installed-file detector can
    // recognize this binary in the PE image.
    let _ = std::hint::black_box(pv_shim::SHIM_MARKER);
    let exe = std::env::current_exe().unwrap_or_default();
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let result = if exe.as_os_str().is_empty() {
        Err("could not determine the path of the PhoenixVencord shim".to_string())
    } else {
        pv_shim::run_shim_for_exe(&exe, &args)
    };
    if let Err(e) = result {
        pv_shim::show_error_dialog(&format!(
            "PhoenixVencord could not start Discord.\n\n{e}\n\nRun `pv-launcher.exe setup` or restore `Discord.exe.pv-backup` in the Discord folder."
        ));
        std::process::exit(1);
    }
    let _ = Path::new("");
}
