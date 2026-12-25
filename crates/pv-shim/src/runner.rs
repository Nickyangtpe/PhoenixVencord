//! Runtime shim execution: spawning `pv-inject.exe`, delegating to backups, and role dispatch.

use crate::args::is_forbidden_client_arg;
use crate::{
    best_effort_self_heal, bundle_dir_for, classify_launcher_args, classify_phoenix_args,
    discover_official_phoenix, injector_args, plan_launch, read_distribution,
    resolve_discord_backup, resolve_shim_role, starts_with_mz, ArgDecision, Distribution,
    LaunchPlan, ShimRole, APP_UPDATER_BACKUP_FILENAME, UPDATE_BACKUP_FILENAME,
};
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

#[cfg(windows)]
use crate::CREATE_NO_WINDOW;
#[cfg(windows)]
use std::os::windows::process::CommandExt;

fn run_injector(
    bundle_dir: &Path,
    phoenix_exe: &Path,
    client_args: &[String],
) -> Result<(), String> {
    let injector = bundle_dir.join("pv-inject.exe");
    let loader = bundle_dir.join("pv_loader.dll");
    if !injector.is_file() {
        return Err(format!("missing injector: {}", injector.display()));
    }
    if !loader.is_file() {
        return Err(format!("missing loader: {}", loader.display()));
    }
    let mut cmd = Command::new(&injector);
    cmd.args(injector_args(phoenix_exe, &loader, client_args))
        .current_dir(bundle_dir)
        .env("PV_MODE", "net-active")
        .env("PV_CONFIG", bundle_dir.join("config.toml"))
        .env("PV_LOG", bundle_dir.join("pv-loader.log"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let output = cmd
        .output()
        .map_err(|e| format!("launch {}: {e}", injector.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "injector exited with {}: {}",
            output.status,
            stderr.trim()
        ));
    }
    Ok(())
}

pub(crate) fn log_shim(bundle_dir: &Path, message: &str) {
    use std::io::Write;
    let path = bundle_dir.join("pv-shim.log");
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(file, "[pv-shim] {message}");
    }
}

pub(crate) fn spawn_delegate(backup: &Path, discord_dir: &Path, args: &[String]) -> Result<(), String> {
    if !backup.is_file() {
        return Err(format!("backup launcher missing: {}", backup.display()));
    }
    let mut cmd = Command::new(backup);
    cmd.args(args)
        .current_dir(discord_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    // Do not wait for the official launcher: when it starts Discord it may
    // live for the whole session, and the shim must not stay resident.
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("launch official launcher {}: {e}", backup.display()))
}

fn spawn_direct_uninjected(phoenix_exe: &Path, client_args: &[String]) -> Result<(), String> {
    let mut args: Vec<String> = Vec::new();
    args.extend(
        client_args
            .iter()
            .filter(|a| !is_forbidden_client_arg(a))
            .cloned(),
    );
    let mut cmd = Command::new(phoenix_exe);
    cmd.args(&args)
        .current_dir(phoenix_exe.parent().unwrap_or_else(|| Path::new(".")))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.spawn()
        .map_err(|e| format!("launch {} directly: {e}", phoenix_exe.display()))?;
    Ok(())
}

fn direct_fallback(discord_dir: &Path, raw_args: &[String]) -> Result<(), String> {
    let ArgDecision::Normal { client_args } = classify_launcher_args(raw_args) else {
        return Err("no official backup launcher is available for this management command".into());
    };
    if read_distribution(&discord_dir.join("launcher_settings.toml")) != Distribution::Phoenix {
        return Err("no official backup launcher is available for the non-Phoenix distribution".into());
    }
    let Some(phoenix_exe) = discover_official_phoenix(discord_dir) else {
        return Err("no Phoenix installation found".into());
    };
    spawn_direct_uninjected(&phoenix_exe, &client_args)
}

fn bundle_has_injection(bundle_dir: &Path) -> bool {
    bundle_dir.join("pv-inject.exe").is_file() && bundle_dir.join("pv_loader.dll").is_file()
}

fn run_root_shim(discord_dir: &Path, args: &[String]) -> Result<(), String> {
    let bundle_for_log = bundle_dir_for(discord_dir);
    best_effort_self_heal(discord_dir, bundle_for_log.as_deref());
    let plan = plan_launch(discord_dir, args);
    match plan {
        LaunchPlan::Inject {
            phoenix_exe,
            bundle_dir,
            client_args,
            raw_args,
        } => match run_injector(&bundle_dir, &phoenix_exe, &client_args) {
            Ok(()) => Ok(()),
            Err(inject_error) => {
                log_shim(
                    &bundle_dir,
                    &format!(
                        "injection failed for {}: {inject_error}",
                        phoenix_exe.display()
                    ),
                );
                let backup = resolve_discord_backup(discord_dir);
                if backup.is_file() {
                    spawn_delegate(&backup, discord_dir, &raw_args)
                } else {
                    direct_fallback(discord_dir, &raw_args).map_err(|fallback| {
                        let msg = format!(
                            "{inject_error}; official backup missing; fallback failed: {fallback}"
                        );
                        log_shim(&bundle_dir, &msg);
                        msg
                    })
                }
            }
        },
        LaunchPlan::Delegate { backup, args } => {
            if backup.is_file() {
                match spawn_delegate(&backup, discord_dir, &args) {
                    Ok(()) => Ok(()),
                    Err(e) => direct_fallback(discord_dir, &args).map_err(|fallback| {
                        let msg = format!("{e}; fallback failed: {fallback}");
                        if let Some(b) = &bundle_for_log {
                            log_shim(b, &msg);
                        }
                        msg
                    }),
                }
            } else {
                direct_fallback(discord_dir, &args).map_err(|fallback| {
                    let msg = format!("backup launcher missing; fallback failed: {fallback}");
                    if let Some(b) = &bundle_for_log {
                        log_shim(b, &msg);
                    }
                    msg
                })
            }
        }
    }
}

/// Direct launch of a shimmed `phoenix-*\\Discord.exe`: inject its own backed-up
/// real binary (`Discord-original.exe`, or legacy `Discord.exe.pv-backup`)
/// without involving the root launcher.
fn run_phoenix_shim(
    discord_dir: &Path,
    phoenix_dir: &Path,
    args: &[String],
) -> Result<(), String> {
    let bundle_for_log = bundle_dir_for(discord_dir);
    best_effort_self_heal(discord_dir, bundle_for_log.as_deref());

    let backup = resolve_discord_backup(phoenix_dir);
    if !(backup.is_file() && starts_with_mz(&backup)) {
        return Err(format!(
            "PhoenixVencord shim at {} has no usable backup at {}; run pv-launcher.exe setup to repair",
            phoenix_dir.join("Discord.exe").display(),
            backup.display()
        ));
    }

    match classify_phoenix_args(args) {
        ArgDecision::Normal { client_args } => {
            let bundle_dir = bundle_dir_for(discord_dir)
                .filter(|b| bundle_has_injection(b));
            let Some(bundle_dir) = bundle_dir else {
                return spawn_delegate(&backup, phoenix_dir, &client_args).map_err(|e| {
                    let msg = format!(
                        "PhoenixVencord injection bundle missing for {}; direct fallback failed: {e}",
                        backup.display()
                    );
                    if let Some(b) = &bundle_for_log {
                        log_shim(b, &msg);
                    }
                    msg
                });
            };
            match run_injector(&bundle_dir, &backup, &client_args) {
                Ok(()) => Ok(()),
                Err(inject_error) => {
                    log_shim(
                        &bundle_dir,
                        &format!(
                            "injection failed for {}: {inject_error}",
                            backup.display()
                        ),
                    );
                    spawn_delegate(&backup, phoenix_dir, &client_args).map_err(|fallback| {
                        let msg = format!(
                            "{inject_error}; direct fallback to real Phoenix failed: {fallback}"
                        );
                        log_shim(&bundle_dir, &msg);
                        msg
                    })
                }
            }
        }
        ArgDecision::Delegate => spawn_delegate(&backup, phoenix_dir, args).map_err(|e| {
            let msg = format!(
                "delegating to backed-up Phoenix {} failed: {e}",
                backup.display()
            );
            if let Some(b) = &bundle_for_log {
                log_shim(b, &msg);
            }
            msg
        }),
    }
}

/// Launch of `app-*\\updater_launcher.exe` (usually because an official launcher
/// or self-heal invoked it). Normal launches inject Phoenix exactly like the
/// root shim; management commands go to its own backed-up updater launcher.
fn run_app_updater_shim(
    discord_dir: &Path,
    app_dir: &Path,
    args: &[String],
) -> Result<(), String> {
    let bundle_for_log = bundle_dir_for(discord_dir);
    best_effort_self_heal(discord_dir, bundle_for_log.as_deref());
    let own_backup = app_dir.join(APP_UPDATER_BACKUP_FILENAME);

    let delegate_own = |raw: &[String]| -> Result<(), String> {
        if own_backup.is_file() && starts_with_mz(&own_backup) {
            spawn_delegate(&own_backup, app_dir, raw)
        } else {
            Err(format!(
                "backup updater launcher missing: {}",
                own_backup.display()
            ))
        }
    };

    match classify_launcher_args(args) {
        ArgDecision::Normal { client_args } => {
            if read_distribution(&discord_dir.join("launcher_settings.toml"))
                != Distribution::Phoenix
            {
                return delegate_own(args);
            }
            let Some(phoenix_exe) = discover_official_phoenix(discord_dir) else {
                return delegate_own(args);
            };
            let Some(bundle_dir) =
                bundle_dir_for(discord_dir).filter(|b| bundle_has_injection(b))
            else {
                return delegate_own(args);
            };
            match run_injector(&bundle_dir, &phoenix_exe, &client_args) {
                Ok(()) => Ok(()),
                Err(inject_error) => {
                    log_shim(
                        &bundle_dir,
                        &format!(
                            "injection failed for {} via updater shim: {inject_error}",
                            phoenix_exe.display()
                        ),
                    );
                    if own_backup.is_file() {
                        spawn_delegate(&own_backup, app_dir, args)
                    } else {
                        direct_fallback(discord_dir, args).map_err(|fallback| {
                            let msg = format!(
                                "{inject_error}; updater backup missing; fallback failed: {fallback}"
                            );
                            log_shim(&bundle_dir, &msg);
                            msg
                        })
                    }
                }
            }
        }
        ArgDecision::Delegate => {
            if own_backup.is_file() {
                spawn_delegate(&own_backup, app_dir, args)
            } else {
                let root_backup = resolve_discord_backup(discord_dir);
                if root_backup.is_file() {
                    spawn_delegate(&root_backup, discord_dir, args)
                } else {
                    direct_fallback(discord_dir, args).map_err(|fallback| {
                        let msg = format!(
                            "updater backup missing; root backup missing; fallback failed: {fallback}"
                        );
                        if let Some(b) = &bundle_for_log {
                            log_shim(b, &msg);
                        }
                        msg
                    })
                }
            }
        }
    }
}

/// Runtime entry for the root `Discord.exe` shim with an explicit Discord
/// directory (kept for tests and callers that already know the directory).
pub fn run_shim(discord_dir: &Path, args: &[String]) -> Result<(), String> {
    run_root_shim(discord_dir, args)
}

/// Launch of root `Update.exe` (used by Windows `HKCU\...\Run` autostart and
/// legacy Squirrel shortcuts). Normal `--processStart Discord.exe` launches
/// inject Phoenix when `distribution = "phoenix"`; management/update flags
/// delegate unchanged to `Update-original.exe`.
fn run_update_shim(discord_dir: &Path, args: &[String]) -> Result<(), String> {
    let bundle_for_log = bundle_dir_for(discord_dir);
    best_effort_self_heal(discord_dir, bundle_for_log.as_deref());
    let own_backup = discord_dir.join(UPDATE_BACKUP_FILENAME);

    let delegate_own = |raw: &[String]| -> Result<(), String> {
        if own_backup.is_file() && starts_with_mz(&own_backup) {
            spawn_delegate(&own_backup, discord_dir, raw)
        } else {
            direct_fallback(discord_dir, raw).map_err(|fallback| {
                format!(
                    "backup Update-original.exe missing; fallback failed: {fallback}"
                )
            })
        }
    };

    match classify_launcher_args(args) {
        ArgDecision::Normal { client_args } => {
            if read_distribution(&discord_dir.join("launcher_settings.toml"))
                != Distribution::Phoenix
            {
                return delegate_own(args);
            }
            let Some(phoenix_exe) = discover_official_phoenix(discord_dir) else {
                return delegate_own(args);
            };
            let Some(bundle_dir) =
                bundle_dir_for(discord_dir).filter(|b| bundle_has_injection(b))
            else {
                return delegate_own(args);
            };
            match run_injector(&bundle_dir, &phoenix_exe, &client_args) {
                Ok(()) => Ok(()),
                Err(inject_error) => {
                    log_shim(
                        &bundle_dir,
                        &format!(
                            "injection failed for {} via Update.exe shim: {inject_error}",
                            phoenix_exe.display()
                        ),
                    );
                    delegate_own(args)
                }
            }
        }
        ArgDecision::Delegate => delegate_own(args),
    }
}

/// Runtime entry used by the `pv-shim` binary. Detects whether the running
/// executable is the root launcher shim, root `Update.exe` shim, a versioned
/// Phoenix shim, or an app updater shim from its own path.
pub fn run_shim_for_exe(exe: &Path, args: &[String]) -> Result<(), String> {
    match resolve_shim_role(exe) {
        ShimRole::Root { discord_dir } => run_root_shim(&discord_dir, args),
        ShimRole::Update { discord_dir } => run_update_shim(&discord_dir, args),
        ShimRole::Phoenix {
            discord_dir,
            phoenix_dir,
        } => run_phoenix_shim(&discord_dir, &phoenix_dir, args),
        ShimRole::AppUpdater { discord_dir, app_dir } => {
            run_app_updater_shim(&discord_dir, &app_dir, args)
        }
    }
}

#[cfg(not(windows))]
pub fn show_error_dialog(message: &str) {
    eprintln!("PhoenixVencord: {message}");
}

#[cfg(windows)]
pub fn show_error_dialog(message: &str) {
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null_mut;
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            hwnd: *mut std::ffi::c_void,
            text: *const u16,
            caption: *const u16,
            utype: u32,
        ) -> i32;
    }
    let text: Vec<u16> = OsStr::new(message)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let caption: Vec<u16> = OsStr::new("PhoenixVencord")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        MessageBoxW(null_mut(), text.as_ptr(), caption.as_ptr(), 0x0000_0010);
    }
}

