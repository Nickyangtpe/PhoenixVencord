use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(path) = env::var("PATH") {
        for p in env::split_paths(&path) {
            let candidate = p.join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let roots = [
        r"C:\Program Files (x86)\Windows Kits\10\bin",
        r"C:\Program Files\Windows Kits\10\bin",
        r"C:\Program Files (x86)\Microsoft Visual Studio",
        r"C:\Program Files\Microsoft Visual Studio",
    ];
    for root in &roots {
        let root_path = Path::new(root);
        if !root_path.exists() {
            continue;
        }
        if let Ok(entries) = walk_for_rc(root_path, 4) {
            if let Some(found) = entries
                .into_iter()
                .find(|p| p.to_string_lossy().to_ascii_lowercase().contains("x64") && p.ends_with("rc.exe"))
            {
                return Some(found);
            }
        }
    }
    None
}

fn walk_for_rc(dir: &Path, depth: usize) -> Result<Vec<PathBuf>, std::io::Error> {
    let mut results = Vec::new();
    if depth == 0 {
        return Ok(results);
    }
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                if let Ok(sub) = walk_for_rc(&p, depth - 1) {
                    results.extend(sub);
                }
            } else if p
                .file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.eq_ignore_ascii_case("rc.exe"))
                .unwrap_or(false)
            {
                results.push(p);
            }
        }
    }
    Ok(results)
}

fn find_discord_ico() -> Option<PathBuf> {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let resources_ico = manifest_dir
        .join("..")
        .join("..")
        .join("resources")
        .join("icons")
        .join("discord-app.ico");
    if resources_ico.is_file() {
        return Some(resources_ico);
    }
    let local_ico = manifest_dir.join("app.ico");
    if local_ico.is_file() {
        return Some(local_ico);
    }
    if let Ok(local) = env::var("LOCALAPPDATA") {
        let p = PathBuf::from(&local).join("Discord").join("app.ico");
        if p.is_file() {
            return Some(p);
        }
        let p_phoenix = PathBuf::from(&local).join("Discord");
        if let Ok(entries) = fs::read_dir(p_phoenix) {
            for entry in entries.flatten() {
                let candidate = entry.path().join("app.ico");
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=../../resources/icons/discord-app.ico");
    println!("cargo:rerun-if-changed=app.ico");
    println!("cargo:rerun-if-changed=build.rs");

    let Some(ico_path) = find_discord_ico() else {
        return;
    };
    let Some(rc_exe) = find_rc_exe() else {
        return;
    };

    let out_dir = match env::var("OUT_DIR") {
        Ok(d) => PathBuf::from(d),
        Err(_) => return,
    };
    let res_path = out_dir.join("icon.res");
    let rc_path = out_dir.join("icon.rc");

    let rc_content = format!("1 ICON \"{}\"\n", ico_path.to_string_lossy().replace('\\', "\\\\"));
    if fs::write(&rc_path, rc_content).is_err() {
        return;
    }

    let status = Command::new(&rc_exe)
        .arg("/fo")
        .arg(&res_path)
        .arg(&rc_path)
        .status();

    if let Ok(status) = status {
        if status.success() && res_path.is_file() {
            println!("cargo:rustc-link-arg={}", res_path.display());
        }
    }
}
