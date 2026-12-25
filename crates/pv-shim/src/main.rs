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
        pv_shim::show_error_dialog(&startup_error_message(&e));
        std::process::exit(1);
    }
    let _ = Path::new("");
}

#[cfg(windows)]
fn os_lang_id() -> u16 {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    unsafe { GetUserDefaultUILanguage() }
}

#[cfg(not(windows))]
fn os_lang_id() -> u16 {
    0x0409
}

fn startup_error_message(error: &str) -> String {
    let lang_id = os_lang_id();
    let primary = lang_id & 0x03FF;
    let sub = (lang_id >> 10) & 0x003F;
    let template = match primary {
        0x04 if sub == 0x02 || sub == 0x04 => {
            "PhoenixVencord 無法啟動 Discord。\n\n{error}\n\n請執行 `pv-launcher.exe setup`，或在 Discord 資料夾中還原 `Discord-original.exe`。"
        }
        0x04 => {
            "PhoenixVencord 無法啟動 Discord。\n\n{error}\n\n請執行 `pv-launcher.exe setup`，或在 Discord 資料夾中還原 `Discord-original.exe`。"
        }
        0x11 => {
            "PhoenixVencord は Discord を起動できませんでした。\n\n{error}\n\n`pv-launcher.exe setup` を実行するか、Discord フォルダー内の `Discord-original.exe` を復元してください。"
        }
        0x12 => {
            "PhoenixVencord가 Discord를 시작하지 못했습니다.\n\n{error}\n\n`pv-launcher.exe setup`를 실행하거나 Discord 폴더에서 `Discord-original.exe`를 복원하세요."
        }
        0x07 => {
            "PhoenixVencord konnte Discord nicht starten.\n\n{error}\n\nFühren Sie `pv-launcher.exe setup` aus oder stellen Sie `Discord-original.exe` im Discord-Ordner wieder her."
        }
        0x0C => {
            "PhoenixVencord n'a pas pu démarrer Discord.\n\n{error}\n\nExécutez `pv-launcher.exe setup` ou restaurez `Discord-original.exe` dans le dossier Discord."
        }
        0x0A => {
            "PhoenixVencord no pudo iniciar Discord.\n\n{error}\n\nEjecuta `pv-launcher.exe setup` o restaura `Discord-original.exe` en la carpeta de Discord."
        }
        0x16 => {
            "O PhoenixVencord não conseguiu iniciar o Discord.\n\n{error}\n\nExecute `pv-launcher.exe setup` ou restaure `Discord-original.exe` na pasta do Discord."
        }
        0x19 => {
            "PhoenixVencord не удалось запустить Discord.\n\n{error}\n\nЗапустите `pv-launcher.exe setup` или восстановите `Discord-original.exe` в папке Discord."
        }
        _ => {
            "PhoenixVencord could not start Discord.\n\n{error}\n\nRun `pv-launcher.exe setup` or restore `Discord-original.exe` in the Discord folder."
        }
    };
    template.replace("{error}", error)
}
