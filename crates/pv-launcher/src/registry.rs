//! Persistent lists of registered isolated copies, custom paths, and hidden paths.

use crate::{default_installed_dir, is_allowed_phoenix_exe, ISOLATED_MARKER};
use std::fs;
use std::path::{Path, PathBuf};

fn isolated_registry_path() -> Option<PathBuf> {
    default_installed_dir().map(|d| d.join("isolated-paths.txt"))
}

pub fn load_registered_isolated_paths() -> Vec<PathBuf> {
    let Some(reg) = isolated_registry_path() else {
        return Vec::new();
    };
    let Ok(raw) = fs::read_to_string(&reg) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut changed = false;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let p = PathBuf::from(trimmed);
        if p.is_dir() && p.join(ISOLATED_MARKER).is_file() {
            if !out.contains(&p) {
                out.push(p);
            }
        } else {
            changed = true;
        }
    }
    if changed {
        let body = out
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("\n");
        let _ = fs::write(&reg, if body.is_empty() { String::new() } else { format!("{body}\n") });
    }
    out
}

pub fn register_isolated_path(dest_dir: &Path) {
    let Some(reg) = isolated_registry_path() else {
        return;
    };
    if let Some(parent) = reg.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut list = load_registered_isolated_paths();
    let norm = dest_dir.to_path_buf();
    if !list.contains(&norm) {
        list.push(norm);
    }
    let body = list
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    let _ = fs::write(&reg, format!("{body}\n"));
}

pub fn unregister_isolated_path(dest_dir: &Path) {
    let Some(reg) = isolated_registry_path() else {
        return;
    };
    let Ok(raw) = fs::read_to_string(&reg) else {
        return;
    };
    let target = dest_dir.to_string_lossy().to_ascii_lowercase();
    let kept: Vec<&str> = raw
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && l.to_ascii_lowercase() != target)
        .collect();
    let body = if kept.is_empty() {
        String::new()
    } else {
        format!("{}\n", kept.join("\n"))
    };
    let _ = fs::write(&reg, body);
}

fn custom_registry_path() -> Option<PathBuf> {
    default_installed_dir().map(|d| d.join("custom-paths.txt"))
}

pub fn load_custom_paths() -> Vec<PathBuf> {
    let Some(reg) = custom_registry_path() else {
        return Vec::new();
    };
    let Ok(raw) = fs::read_to_string(&reg) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut changed = false;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let p = PathBuf::from(trimmed);
        if p.is_file() && is_allowed_phoenix_exe(&p) {
            if !out.contains(&p) {
                out.push(p);
            }
        } else {
            changed = true;
        }
    }
    if changed {
        let body = out
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("\n");
        let _ = fs::write(
            &reg,
            if body.is_empty() {
                String::new()
            } else {
                format!("{body}\n")
            },
        );
    }
    out
}

pub fn save_custom_path(exe: &Path) {
    let Some(reg) = custom_registry_path() else {
        return;
    };
    if let Some(parent) = reg.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut list = load_custom_paths();
    let norm = exe.to_path_buf();
    if !list.contains(&norm) {
        list.push(norm);
    }
    let body = list
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    let _ = fs::write(&reg, format!("{body}\n"));
}

pub fn remove_custom_path(exe: &Path) {
    let Some(reg) = custom_registry_path() else {
        return;
    };
    let target = exe.to_string_lossy().to_ascii_lowercase();
    let kept: Vec<PathBuf> = load_custom_paths()
        .into_iter()
        .filter(|p| p.to_string_lossy().to_ascii_lowercase() != target)
        .collect();
    let body = kept
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    let _ = fs::write(
        &reg,
        if body.is_empty() {
            String::new()
        } else {
            format!("{body}\n")
        },
    );
}

fn hidden_registry_path() -> Option<PathBuf> {
    default_installed_dir().map(|d| d.join("hidden-paths.txt"))
}

pub fn load_hidden_paths() -> Vec<PathBuf> {
    let Some(reg) = hidden_registry_path() else {
        return Vec::new();
    };
    let Ok(raw) = fs::read_to_string(&reg) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let p = PathBuf::from(trimmed);
        if !out
            .iter()
            .any(|x: &PathBuf| x.to_string_lossy().eq_ignore_ascii_case(trimmed))
        {
            out.push(p);
        }
    }
    out
}

fn write_hidden_paths(list: &[PathBuf]) {
    let Some(reg) = hidden_registry_path() else {
        return;
    };
    if let Some(parent) = reg.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let body = list
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    let _ = fs::write(
        &reg,
        if body.is_empty() {
            String::new()
        } else {
            format!("{body}\n")
        },
    );
}

pub fn save_hidden_path(exe: &Path) {
    let mut list = load_hidden_paths();
    let target = exe.to_string_lossy().to_ascii_lowercase();
    if !list
        .iter()
        .any(|p| p.to_string_lossy().to_ascii_lowercase() == target)
    {
        list.push(exe.to_path_buf());
        write_hidden_paths(&list);
    }
}

pub fn remove_hidden_path(exe: &Path) {
    let target = exe.to_string_lossy().to_ascii_lowercase();
    let list: Vec<PathBuf> = load_hidden_paths()
        .into_iter()
        .filter(|p| p.to_string_lossy().to_ascii_lowercase() != target)
        .collect();
    write_hidden_paths(&list);
}

pub fn clear_hidden_paths() {
    write_hidden_paths(&[]);
}

