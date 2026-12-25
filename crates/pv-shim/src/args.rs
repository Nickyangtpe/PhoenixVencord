//! Argument classification and launch planning for root and Phoenix shims.

use crate::{
    bundle_dir_for, discover_official_phoenix, read_distribution, resolve_discord_backup,
    ArgDecision, Distribution, LaunchPlan, MANAGEMENT_FLAGS,
};
use std::ffi::OsString;
use std::path::Path;

pub(crate) fn is_forbidden_client_arg(arg: &str) -> bool {
    let lower = arg.to_ascii_lowercase();
    lower == "--start-minimized" || lower.starts_with("--start-minimized=")
}

/// Splits a `--process-start-args` string into arguments, honoring simple
/// double-quote grouping and backslash escapes.
pub fn split_windows_args(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut has_token = false;
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                has_token = true;
            }
            '\\' if in_quotes && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
                has_token = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if has_token {
                    out.push(std::mem::take(&mut cur));
                    has_token = false;
                }
            }
            c => {
                cur.push(c);
                has_token = true;
            }
        }
    }
    if has_token {
        out.push(cur);
    }
    out
}

fn is_discord_exe_name(target: &str) -> bool {
    let target = target.trim_matches('"');
    let base = target.rsplit(['\\', '/']).next().unwrap_or(target);
    base.eq_ignore_ascii_case("Discord.exe")
}

/// Classifies root-launcher arguments. Only plain launches and the Squirrel
/// `--processStart Discord.exe [--process-start-args ...]` form are treated as
/// normal client launches; every management, unknown or other-process form is
/// delegated to the backed-up official launcher unchanged.
pub fn classify_launcher_args(args: &[String]) -> ArgDecision {
    let mut i = 0usize;
    let mut nested: Vec<String> = Vec::new();
    let mut saw_process_start = false;
    while i < args.len() {
        let arg = &args[i];
        let lower = arg.to_ascii_lowercase();
        if lower == "--processstart" {
            let Some(target) = args.get(i + 1) else {
                return ArgDecision::Delegate;
            };
            if saw_process_start || !is_discord_exe_name(target) {
                return ArgDecision::Delegate;
            }
            saw_process_start = true;
            i += 2;
        } else if lower == "--process-start-args" {
            let Some(value) = args.get(i + 1) else {
                return ArgDecision::Delegate;
            };
            nested.extend(split_windows_args(value));
            i += 2;
        } else if MANAGEMENT_FLAGS.contains(&lower.as_str()) {
            return ArgDecision::Delegate;
        } else {
            return ArgDecision::Delegate;
        }
    }
    let client_args = nested
        .into_iter()
        .filter(|a| !is_forbidden_client_arg(a))
        .collect();
    ArgDecision::Normal { client_args }
}

/// Classifies arguments passed directly to a versioned `phoenix-*\\Discord.exe`.
/// Normal client launches forward every argument (except the forbidden
/// `--start-minimized`); management/update or Squirrel process-start forms are
/// delegated unchanged to the backed-up real binary.
pub fn classify_phoenix_args(args: &[String]) -> ArgDecision {
    for arg in args {
        let lower = arg.to_ascii_lowercase();
        if MANAGEMENT_FLAGS.contains(&lower.as_str())
            || lower == "--processstart"
            || lower.starts_with("--processstart=")
            || lower == "--process-start-args"
            || lower.starts_with("--process-start-args=")
            || lower.starts_with("--processstartandwait")
        {
            return ArgDecision::Delegate;
        }
    }
    ArgDecision::Normal {
        client_args: args
            .iter()
            .filter(|a| !is_forbidden_client_arg(a))
            .cloned()
            .collect(),
    }
}

/// Decides whether a root `Discord.exe` launch should inject Phoenix, or be
/// handed to the official backup launcher.
pub fn plan_launch(discord_dir: &Path, args: &[String]) -> LaunchPlan {
    let backup = resolve_discord_backup(discord_dir);
    let ArgDecision::Normal { client_args } = classify_launcher_args(args) else {
        return LaunchPlan::Delegate {
            backup,
            args: args.to_vec(),
        };
    };
    if read_distribution(&discord_dir.join("launcher_settings.toml")) != Distribution::Phoenix {
        return LaunchPlan::Delegate {
            backup,
            args: args.to_vec(),
        };
    }
    let Some(phoenix_exe) = discover_official_phoenix(discord_dir) else {
        return LaunchPlan::Delegate {
            backup,
            args: args.to_vec(),
        };
    };
    let Some(bundle_dir) = bundle_dir_for(discord_dir) else {
        return LaunchPlan::Delegate {
            backup,
            args: args.to_vec(),
        };
    };
    if !bundle_dir.join("pv-inject.exe").is_file() || !bundle_dir.join("pv_loader.dll").is_file() {
        return LaunchPlan::Delegate {
            backup,
            args: args.to_vec(),
        };
    }
    LaunchPlan::Inject {
        phoenix_exe,
        bundle_dir,
        client_args,
        raw_args: args.to_vec(),
    }
}

pub fn injector_args(phoenix_exe: &Path, loader_dll: &Path, client_args: &[String]) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec![
        phoenix_exe.as_os_str().to_os_string(),
        loader_dll.as_os_str().to_os_string(),
        "--".into(),
    ];
    args.extend(
        client_args
            .iter()
            .filter(|a| !is_forbidden_client_arg(a))
            .map(OsString::from),
    );
    args
}

