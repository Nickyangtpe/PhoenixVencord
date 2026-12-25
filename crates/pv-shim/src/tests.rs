//! Unit tests for pv-shim.

use super::*;

const SHIM_BYTES_V1: &[u8] = b"MZ-shim-v1-PHOENIXVENCORD_AUTO_INJECT_SHIM_V1-payload";
const SHIM_BYTES_V2: &[u8] = b"MZ-shim-v2-PHOENIXVENCORD_AUTO_INJECT_SHIM_V1-payload-longer";

struct Fixture {
    base: PathBuf,
    discord_dir: PathBuf,
    bundle_dir: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let base = std::env::temp_dir()
            .join("PhoenixVencord")
            .join("local")
            .join(format!("pv_shim_test_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let discord_dir = base
            .join("AppData")
            .join("Local")
            .join("Discord");
        let bundle_dir = base
            .join("AppData")
            .join("Local")
            .join("PhoenixVencord");
        fs::create_dir_all(&discord_dir).unwrap();
        fs::create_dir_all(&bundle_dir).unwrap();
        Fixture {
            base,
            discord_dir,
            bundle_dir,
        }
    }

    fn write_bundle(&self, shim_bytes: &[u8]) {
        fs::write(self.bundle_dir.join("pv-inject.exe"), b"MZ").unwrap();
        fs::write(self.bundle_dir.join("pv_loader.dll"), b"MZ").unwrap();
        fs::write(self.bundle_dir.join("config.toml"), b"").unwrap();
        fs::write(self.bundle_dir.join("pv-shim.exe"), shim_bytes).unwrap();
    }

    fn write_phoenix(&self, version: &str) -> PathBuf {
        let dir = self.discord_dir.join(format!("phoenix-{version}"));
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("Discord.exe");
        fs::write(&exe, b"MZ-phoenix").unwrap();
        exe
    }

    fn write_phoenix_with(&self, version: &str, bytes: &[u8]) -> PathBuf {
        let dir = self.discord_dir.join(format!("phoenix-{version}"));
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("Discord.exe");
        fs::write(&exe, bytes).unwrap();
        exe
    }

    fn write_app(&self, version: &str, bytes: &[u8]) -> PathBuf {
        let dir = self.discord_dir.join(format!("app-{version}"));
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join(APP_UPDATER_EXE);
        fs::write(&exe, bytes).unwrap();
        exe
    }

    fn write_settings(&self, text: &str) {
        fs::write(self.discord_dir.join("launcher_settings.toml"), text).unwrap();
    }

    fn write_root(&self, bytes: &[u8]) {
        fs::write(self.discord_dir.join("Discord.exe"), bytes).unwrap();
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

#[test]
fn classifies_normal_launch_and_management_args() {
    assert_eq!(
        classify_launcher_args(&[]),
        ArgDecision::Normal { client_args: vec![] }
    );
    assert_eq!(
        classify_launcher_args(&["--processStart".into(), "Discord.exe".into()]),
        ArgDecision::Normal { client_args: vec![] }
    );
    assert_eq!(
        classify_launcher_args(&[
            "--processStart".into(),
            "Discord.exe".into(),
            "--process-start-args".into(),
            "--start-inactive".into(),
        ]),
        ArgDecision::Normal {
            client_args: vec!["--start-inactive".into()]
        }
    );
    assert_eq!(
        classify_launcher_args(&[
            "--processStart".into(),
            "Discord.exe".into(),
            "--process-start-args".into(),
            "--start-inactive --title=\"a b\" --start-minimized".into(),
        ]),
        ArgDecision::Normal {
            client_args: vec!["--start-inactive".into(), "--title=a b".into()]
        }
    );
    assert_eq!(
        classify_launcher_args(&["--start-minimized".into()]),
        ArgDecision::Delegate
    );
    for delegate in [
        vec!["--update".to_string()],
        vec!["--install".to_string()],
        vec!["--uninstall".to_string()],
        vec!["--download".to_string()],
        vec!["--checkForUpdate".to_string()],
        vec!["--updateSelf".to_string()],
        vec!["--createShortcut".to_string()],
        vec!["--removeShortcut".to_string()],
        vec!["--releasify".to_string()],
        vec!["--processStart".into(), "Update.exe".into()],
        vec!["--processStartAndWait".into(), "Discord.exe".into()],
        vec!["--processStart".into()],
        vec!["--unknown".into()],
        vec!["positional".into()],
    ] {
        assert_eq!(
            classify_launcher_args(&delegate),
            ArgDecision::Delegate,
            "expected delegate for {delegate:?}"
        );
    }
}

#[test]
fn parses_distribution_setting() {
    let fx = Fixture::new("dist");
    let settings = fx.discord_dir.join("launcher_settings.toml");
    assert_eq!(read_distribution(&settings), Distribution::Missing);
    fs::write(&settings, "distribution = \"phoenix\"\n").unwrap();
    assert_eq!(read_distribution(&settings), Distribution::Phoenix);
    fs::write(&settings, "# comment\ndistribution='app' # x\n").unwrap();
    assert_eq!(read_distribution(&settings), Distribution::Other);
    fs::write(
        &settings,
        "distribution = \"phoenix\"\ndistribution = \"app\"\n",
    )
    .unwrap();
    assert_eq!(read_distribution(&settings), Distribution::Ambiguous);
}

#[test]
fn plans_inject_only_for_phoenix_distribution_and_valid_layout() {
    let fx = Fixture::new("plan");
    fx.write_bundle(SHIM_BYTES_V1);
    fx.write_settings("distribution = \"phoenix\"\n");
    let old = fx.write_phoenix("2.0.100001");
    let newest = fx.write_phoenix("2.0.100002");
    let app_dir = fx.discord_dir.join("app-1.0.9999");
    fs::create_dir_all(&app_dir).unwrap();
    fs::write(app_dir.join("Discord.exe"), b"MZ").unwrap();

    let plan = plan_launch(
        &fx.discord_dir,
        &[
            "--processStart".into(),
            "Discord.exe".into(),
            "--process-start-args".into(),
            "--start-inactive".into(),
        ],
    );
    match plan {
        LaunchPlan::Inject {
            phoenix_exe,
            bundle_dir,
            client_args,
            ..
        } => {
            assert_eq!(phoenix_exe, newest);
            assert_ne!(phoenix_exe, old);
            assert_eq!(bundle_dir, fx.bundle_dir);
            assert_eq!(client_args, vec!["--start-inactive".to_string()]);
        }
        other => panic!("expected inject plan, got {other:?}"),
    }

    fx.write_settings("distribution = \"app\"\n");
    assert!(matches!(
        plan_launch(&fx.discord_dir, &[]),
        LaunchPlan::Delegate { .. }
    ));
    fx.write_settings("distribution = \"phoenix\"\n");
    assert!(matches!(
        plan_launch(&fx.discord_dir, &["--update".into()]),
        LaunchPlan::Delegate { .. }
    ));
    fs::remove_file(fx.bundle_dir.join("pv_loader.dll")).unwrap();
    assert!(matches!(
        plan_launch(&fx.discord_dir, &[]),
        LaunchPlan::Delegate { .. }
    ));
}

#[test]
fn injector_args_match_launcher_contract_and_filter_forbidden() {
    let rendered: Vec<String> = injector_args(
        Path::new(r"C:\X\phoenix-2.0.1\Discord.exe"),
        Path::new(r"C:\X\pv_loader.dll"),
        &[
            "--start-inactive".into(),
            "--start-minimized".into(),
            "--start-minimized=1".into(),
        ],
    )
    .into_iter()
    .map(|a| a.to_string_lossy().into_owned())
    .collect();
    assert_eq!(rendered[0], r"C:\X\phoenix-2.0.1\Discord.exe");
    assert_eq!(rendered[1], r"C:\X\pv_loader.dll");
    assert!(!rendered.windows(2).any(|w| w == ["--secrets", "file"]));
    assert!(!rendered.contains(&"--multi-instance".to_string()));
    assert!(!rendered.contains(&"--no-store".to_string()));
    assert!(rendered.contains(&"--start-inactive".to_string()));
    assert!(!rendered.iter().any(|a| a.starts_with("--start-minimized")));
}

#[test]
fn installs_backs_up_updates_and_restores() {
    let fx = Fixture::new("install");
    fx.write_bundle(SHIM_BYTES_V1);
    fx.write_settings("distribution = \"phoenix\"\n");
    fx.write_phoenix("2.0.100002");
    let official_v1 = b"MZ official launcher v1";
    fx.write_root(official_v1);

    assert_eq!(
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
        AutoInjectOutcome::Applied
    );
    assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), SHIM_BYTES_V1);
    assert_eq!(
        fs::read(fx.discord_dir.join(BACKUP_FILENAME)).unwrap(),
        official_v1
    );
    assert_eq!(auto_inject_status(&fx.bundle_dir), AutoInjectStatus::Active);

    // Idempotent reinstall keeps the original official backup.
    assert_eq!(
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
        AutoInjectOutcome::AlreadyActive
    );
    assert_eq!(
        fs::read(fx.discord_dir.join(BACKUP_FILENAME)).unwrap(),
        official_v1
    );

    // Upgrading the shim updates root but preserves the backup.
    fx.write_bundle(SHIM_BYTES_V2);
    assert_eq!(
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
        AutoInjectOutcome::UpdatedShim
    );
    assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), SHIM_BYTES_V2);
    assert_eq!(
        fs::read(fx.discord_dir.join(BACKUP_FILENAME)).unwrap(),
        official_v1
    );

    // An official update overwrites root; setup backs up the new official
    // launcher and reinstalls the shim.
    let official_v2 = b"MZ official launcher v2 newer";
    fx.write_root(official_v2);
    assert_eq!(
        auto_inject_status(&fx.bundle_dir),
        AutoInjectStatus::OverwrittenByOfficialUpdate
    );
    assert_eq!(
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
        AutoInjectOutcome::Applied
    );
    assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), SHIM_BYTES_V2);
    assert_eq!(
        fs::read(fx.discord_dir.join(BACKUP_FILENAME)).unwrap(),
        official_v2
    );

    assert_eq!(
        uninstall_auto_inject(&fx.bundle_dir).unwrap(),
        UninstallOutcome::Restored
    );
    assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), official_v2);
    assert!(!fx.discord_dir.join(BACKUP_FILENAME).exists());
    assert!(!state_path(&fx.bundle_dir).exists());
    assert_eq!(
        auto_inject_status(&fx.bundle_dir),
        AutoInjectStatus::NotInstalled
    );
}

#[test]
fn uninstall_keeps_official_update_and_handles_missing_backup() {
    let fx = Fixture::new("uninstall_official");
    fx.write_bundle(SHIM_BYTES_V1);
    fx.write_settings("distribution = \"phoenix\"\n");
    fx.write_phoenix("2.0.100002");
    fx.write_root(b"MZ official v1");
    install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap();
    let official_v2 = b"MZ official v2 from update";
    fx.write_root(official_v2);
    assert_eq!(
        uninstall_auto_inject(&fx.bundle_dir).unwrap(),
        UninstallOutcome::LeftOfficialLauncher
    );
    assert_eq!(
        fs::read(fx.discord_dir.join("Discord.exe")).unwrap(),
        official_v2
    );
    assert!(!fx.discord_dir.join(BACKUP_FILENAME).exists());
    assert!(!state_path(&fx.bundle_dir).exists());

    let fx2 = Fixture::new("missing_backup");
    fx2.write_bundle(SHIM_BYTES_V1);
    fx2.write_settings("distribution = \"phoenix\"\n");
    fx2.write_phoenix("2.0.100002");
    fx2.write_root(b"MZ official v1");
    install_auto_inject(&fx2.discord_dir, &fx2.bundle_dir).unwrap();
    fs::remove_file(fx2.discord_dir.join(BACKUP_FILENAME)).unwrap();
    assert!(uninstall_auto_inject(&fx2.bundle_dir).is_err());
    assert_eq!(
        fs::read(fx2.discord_dir.join("Discord.exe")).unwrap(),
        SHIM_BYTES_V1
    );
    assert!(state_path(&fx2.bundle_dir).exists());

    // Recovery from the observed identical app-*\\updater_launcher.exe copy.
    let app_dir = fx2.discord_dir.join("app-1.0.9275");
    fs::create_dir_all(&app_dir).unwrap();
    let recovered = b"MZ official recovered from app updater_launcher";
    fs::write(app_dir.join("updater_launcher.exe"), recovered).unwrap();
    assert_eq!(
        install_auto_inject(&fx2.discord_dir, &fx2.bundle_dir).unwrap(),
        AutoInjectOutcome::Applied
    );
    assert_eq!(
        fs::read(fx2.discord_dir.join(BACKUP_FILENAME)).unwrap(),
        recovered
    );
    assert_eq!(
        uninstall_auto_inject(&fx2.bundle_dir).unwrap(),
        UninstallOutcome::Restored
    );
    assert_eq!(
        fs::read(fx2.discord_dir.join("Discord.exe")).unwrap(),
        recovered
    );
}

#[test]
fn skips_missing_root_and_refuses_non_pe_root() {
    let fx = Fixture::new("guards");
    fx.write_bundle(SHIM_BYTES_V1);
    assert_eq!(
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
        AutoInjectOutcome::SkippedNoLauncher
    );
    fx.write_root(b"not a PE file");
    assert!(install_auto_inject(&fx.discord_dir, &fx.bundle_dir).is_err());
    assert_eq!(
        fs::read(fx.discord_dir.join("Discord.exe")).unwrap(),
        b"not a PE file"
    );
    assert!(!fx.discord_dir.join(BACKUP_FILENAME).exists());
}

#[cfg(windows)]
#[test]
fn spawns_backup_with_non_exe_suffix_without_console() {
    let fx = Fixture::new("delegate_spawn");
    let comspec = std::env::var_os("ComSpec")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows\System32\cmd.exe"));
    let backup = fx.discord_dir.join(BACKUP_FILENAME);
    fs::copy(&comspec, &backup).unwrap();
    let marker = fx.discord_dir.join("delegated.txt");
    // `cmd /c` quoting is fragile for arguments with escaped quotes; use a
    // relative redirection target in the working directory instead.
    spawn_delegate(
        &backup,
        &fx.discord_dir,
        &["/c".to_string(), "echo ok>delegated.txt".to_string()],
    )
    .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !marker.is_file() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    assert_eq!(fs::read_to_string(&marker).unwrap().trim(), "ok");
}

#[test]
fn picks_newest_phoenix_with_numeric_version_order() {
    let fx = Fixture::new("versions");
    fx.write_bundle(SHIM_BYTES_V1);
    fx.write_settings("distribution = \"phoenix\"\n");
    fx.write_phoenix("2.0.99999");
    let newest = fx.write_phoenix("2.0.101989");
    fx.write_phoenix("2.0.101652");
    match plan_launch(&fx.discord_dir, &[]) {
        LaunchPlan::Inject { phoenix_exe, .. } => assert_eq!(phoenix_exe, newest),
        other => panic!("expected inject plan, got {other:?}"),
    }
}

#[test]
fn repairs_invalid_backup_from_app_updater_launcher_and_handles_corrupt_state() {
    let fx = Fixture::new("repair_invalid_backup");
    fx.write_bundle(SHIM_BYTES_V1);
    fx.write_settings("distribution = \"phoenix\"\n");
    fx.write_phoenix("2.0.100002");
    fx.write_root(b"MZ official v1");
    install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap();

    // Simulate a truncated/corrupt backup while root is still the shim.
    fs::write(fx.discord_dir.join(BACKUP_FILENAME), b"XX").unwrap();
    let app_dir = fx.discord_dir.join("app-1.0.9275");
    fs::create_dir_all(&app_dir).unwrap();
    let recovered = b"MZ official from app updater_launcher";
    fs::write(app_dir.join("updater_launcher.exe"), recovered).unwrap();
    assert_eq!(
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
        AutoInjectOutcome::Applied
    );
    assert_eq!(
        fs::read(fx.discord_dir.join(BACKUP_FILENAME)).unwrap(),
        recovered
    );

    // Corrupt state file: uninstall still restores from the adjacent
    // backup using the derived sibling Discord directory.
    fs::write(state_path(&fx.bundle_dir), b"not json").unwrap();
    assert_eq!(
        auto_inject_status(&fx.bundle_dir),
        AutoInjectStatus::StateUnreadable
    );
    assert_eq!(
        uninstall_auto_inject(&fx.bundle_dir).unwrap(),
        UninstallOutcome::Restored
    );
    assert_eq!(
        fs::read(fx.discord_dir.join("Discord.exe")).unwrap(),
        recovered
    );
    assert!(!fx.discord_dir.join(BACKUP_FILENAME).exists());
    assert!(!state_path(&fx.bundle_dir).exists());
}

#[test]
fn resolves_shim_roles_and_runtime_exe() {
    let fx = Fixture::new("roles");
    let root = fx.discord_dir.join("Discord.exe");
    fs::write(&root, SHIM_BYTES_V1).unwrap();
    let phoenix_exe = fx.write_phoenix("2.0.100002");
    let app_exe = fx.write_app("1.0.9999", b"MZ-app-updater");
    let canonical_root_dir = fs::canonicalize(&fx.discord_dir).unwrap();
    let canonical_phoenix_dir =
        fs::canonicalize(fx.discord_dir.join("phoenix-2.0.100002")).unwrap();
    let canonical_app_dir = fs::canonicalize(fx.discord_dir.join("app-1.0.9999")).unwrap();

    assert_eq!(
        resolve_shim_role(&root),
        ShimRole::Root {
            discord_dir: canonical_root_dir.clone()
        }
    );
    assert_eq!(
        resolve_shim_role(&phoenix_exe),
        ShimRole::Phoenix {
            discord_dir: canonical_root_dir.clone(),
            phoenix_dir: canonical_phoenix_dir.clone()
        }
    );
    assert_eq!(
        resolve_shim_role(&app_exe),
        ShimRole::AppUpdater {
            discord_dir: canonical_root_dir.clone(),
            app_dir: canonical_app_dir.clone()
        }
    );
    let update_exe = fx.discord_dir.join(UPDATE_EXE_FILENAME);
    fs::write(&update_exe, b"MZ-squirrel-update").unwrap();
    assert_eq!(
        resolve_shim_role(&update_exe),
        ShimRole::Update {
            discord_dir: canonical_root_dir.clone()
        }
    );
    // Unrelated locations fall back to root semantics.
    let stray = fx.base.join("other").join("Discord.exe");
    assert!(matches!(resolve_shim_role(&stray), ShimRole::Root { .. }));
    // A real (unshimmed) Phoenix executable is its own runtime target.
    assert_eq!(
        phoenix_runtime_exe(&fx.discord_dir.join("phoenix-2.0.100002")),
        Some(phoenix_exe.clone())
    );
    // A shim next to a real backup resolves to the backup; missing backup
    // fails closed.
    fs::write(&phoenix_exe, SHIM_BYTES_V1).unwrap();
    assert_eq!(phoenix_runtime_exe(&phoenix_exe.parent().unwrap()), None);
    fs::write(
        fx.discord_dir
            .join("phoenix-2.0.100002")
            .join(PHOENIX_BACKUP_FILENAME),
        b"MZ-real-phoenix",
    )
    .unwrap();
    assert_eq!(
        phoenix_runtime_exe(&phoenix_exe.parent().unwrap()),
        Some(
            fx.discord_dir
                .join("phoenix-2.0.100002")
                .join(PHOENIX_BACKUP_FILENAME)
        )
    );
}

#[test]
fn shims_and_restores_root_update_exe() {
    let fx = Fixture::new("update_exe");
    fx.write_bundle(SHIM_BYTES_V1);
    fx.write_settings("distribution = \"phoenix\"\n");
    fx.write_phoenix("2.0.100002");
    fx.write_root(b"MZ official root launcher");
    let official_update = b"MZ official squirrel Update.exe";
    let update_exe = fx.discord_dir.join(UPDATE_EXE_FILENAME);
    let update_backup = fx.discord_dir.join(UPDATE_BACKUP_FILENAME);
    fs::write(&update_exe, official_update).unwrap();

    assert_eq!(
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
        AutoInjectOutcome::Applied
    );
    assert_eq!(fs::read(&update_exe).unwrap(), SHIM_BYTES_V1);
    assert_eq!(fs::read(&update_backup).unwrap(), official_update);
    assert_eq!(auto_inject_status(&fx.bundle_dir), AutoInjectStatus::Active);

    // Idempotent reinstall leaves backup untouched.
    assert_eq!(
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
        AutoInjectOutcome::AlreadyActive
    );
    assert_eq!(fs::read(&update_backup).unwrap(), official_update);

    // Unshimmed Update.exe is detected by status and self_heal_needed.
    let newer_update = b"MZ newer official Update.exe";
    fs::write(&update_exe, newer_update).unwrap();
    assert_eq!(
        auto_inject_status(&fx.bundle_dir),
        AutoInjectStatus::PartiallyActive
    );
    assert!(self_heal_needed(&fx.discord_dir));

    // Uninstall restores root Discord.exe but never overwrites a newer official Update.exe.
    assert_eq!(
        uninstall_auto_inject(&fx.bundle_dir).unwrap(),
        UninstallOutcome::Restored
    );
    assert_eq!(fs::read(&update_exe).unwrap(), newer_update);
    assert!(!update_backup.exists());

    // Reinstall and normal uninstall restores original Update.exe.
    assert_eq!(
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
        AutoInjectOutcome::Applied
    );
    assert_eq!(fs::read(&update_exe).unwrap(), SHIM_BYTES_V1);
    assert_eq!(fs::read(&update_backup).unwrap(), newer_update);
    assert_eq!(
        uninstall_auto_inject(&fx.bundle_dir).unwrap(),
        UninstallOutcome::Restored
    );
    assert_eq!(fs::read(&update_exe).unwrap(), newer_update);
    assert!(!update_backup.exists());
}

#[test]
fn classify_phoenix_args_forwards_normal_launch_and_delegates_management() {
    assert_eq!(
        classify_phoenix_args(&[
            "--multi-instance".into(),
            "--start-inactive".into(),
            "--start-minimized".into(),
        ]),
        ArgDecision::Normal {
            client_args: vec!["--multi-instance".into(), "--start-inactive".into()]
        }
    );
    assert_eq!(
        classify_phoenix_args(&[]),
        ArgDecision::Normal { client_args: vec![] }
    );
    for delegate in [
        vec!["--update".to_string()],
        vec!["--processStart".to_string(), "Discord.exe".to_string()],
        vec!["--processStart=Discord.exe".to_string()],
        vec!["--process-start-args".to_string(), "x".to_string()],
        vec!["--processStartAndWait".to_string()],
        vec!["--install".to_string()],
    ] {
        assert_eq!(
            classify_phoenix_args(&delegate),
            ArgDecision::Delegate,
            "expected delegate for {delegate:?}"
        );
    }
}

#[test]
fn shims_root_phoenix_and_app_updater_and_restores_all() {
    let fx = Fixture::new("all_children");
    fx.write_bundle(SHIM_BYTES_V1);
    fx.write_settings("distribution = \"phoenix\"\n");
    let root_official = b"MZ official root launcher v1";
    fx.write_root(root_official);
    let phoenix_exe = fx.write_phoenix_with("2.0.100002", b"MZ-phoenix-runtime");
    let old_phoenix = fx.write_phoenix_with("2.0.100001", b"MZ-old-phoenix-runtime");
    let app_exe = fx.write_app("1.0.9999", b"MZ-app-updater");

    assert_eq!(
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
        AutoInjectOutcome::Applied
    );
    assert_eq!(fs::read(&fx.discord_dir.join("Discord.exe")).unwrap(), SHIM_BYTES_V1);
    assert_eq!(fs::read(fx.discord_dir.join(BACKUP_FILENAME)).unwrap(), root_official);
    for (exe, backup, real) in [
        (&phoenix_exe, PHOENIX_BACKUP_FILENAME, b"MZ-phoenix-runtime".as_slice()),
        (&old_phoenix, PHOENIX_BACKUP_FILENAME, b"MZ-old-phoenix-runtime".as_slice()),
        (&app_exe, APP_UPDATER_BACKUP_FILENAME, b"MZ-app-updater".as_slice()),
    ] {
        assert_eq!(fs::read(exe).unwrap(), SHIM_BYTES_V1);
        let backup_path = exe.parent().unwrap().join(backup);
        assert_eq!(fs::read(&backup_path).unwrap(), real);
    }

    // State records every shimmed child with real hashes/sizes.
    let state: Value =
        serde_json::from_str(&fs::read_to_string(state_path(&fx.bundle_dir)).unwrap()).unwrap();
    let phoenix = state.get("phoenix").and_then(Value::as_array).unwrap();
    assert_eq!(phoenix.len(), 2);
    assert_eq!(phoenix[0].get("version").and_then(Value::as_str), Some("2.0.100001"));
    assert_eq!(
        phoenix[1].get("official_sha256").and_then(Value::as_str),
        Some(sha256_bytes(b"MZ-phoenix-runtime").as_str())
    );
    let app = state.get("app").and_then(Value::as_array).unwrap();
    assert_eq!(app.len(), 1);
    assert_eq!(app[0].get("version").and_then(Value::as_str), Some("1.0.9999"));

    assert_eq!(auto_inject_status(&fx.bundle_dir), AutoInjectStatus::Active);
    assert!(!self_heal_needed(&fx.discord_dir));
    match plan_launch(&fx.discord_dir, &[]) {
        LaunchPlan::Inject { phoenix_exe, .. } => {
            assert_eq!(
                phoenix_exe,
                fx.discord_dir
                    .join("phoenix-2.0.100002")
                    .join(PHOENIX_BACKUP_FILENAME)
            );
        }
        other => panic!("expected inject plan, got {other:?}"),
    }

    // Idempotent when everything is already shimmed.
    assert_eq!(
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
        AutoInjectOutcome::AlreadyActive
    );

    assert_eq!(
        uninstall_auto_inject(&fx.bundle_dir).unwrap(),
        UninstallOutcome::Restored
    );
    assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), root_official);
    assert_eq!(fs::read(&phoenix_exe).unwrap(), b"MZ-phoenix-runtime");
    assert_eq!(fs::read(&old_phoenix).unwrap(), b"MZ-old-phoenix-runtime");
    assert_eq!(fs::read(&app_exe).unwrap(), b"MZ-app-updater");
    for path in [
        fx.discord_dir.join(BACKUP_FILENAME),
        phoenix_exe.parent().unwrap().join(PHOENIX_BACKUP_FILENAME),
        old_phoenix.parent().unwrap().join(PHOENIX_BACKUP_FILENAME),
        app_exe.parent().unwrap().join(APP_UPDATER_BACKUP_FILENAME),
    ] {
        assert!(!path.exists(), "{} should be removed", path.display());
    }
    assert!(!state_path(&fx.bundle_dir).exists());
    assert_eq!(auto_inject_status(&fx.bundle_dir), AutoInjectStatus::NotInstalled);
}

#[test]
fn status_and_self_heal_cover_new_version_and_root_overwrite() {
    let fx = Fixture::new("selfheal");
    fx.write_bundle(SHIM_BYTES_V1);
    fx.write_settings("distribution = \"phoenix\"\n");
    fx.write_root(b"MZ official root v1");
    fx.write_phoenix_with("2.0.100002", b"MZ-phoenix-runtime");
    fx.write_app("1.0.9999", b"MZ-app-updater");
    install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap();

    // Official update adds a new Phoenix and app directory without a shim.
    let new_phoenix = fx.write_phoenix_with("2.0.100003", b"MZ-new-phoenix-runtime");
    let new_app = fx.write_app("1.0.10000", b"MZ-new-app-updater");
    assert!(self_heal_needed(&fx.discord_dir));
    assert_eq!(
        auto_inject_status(&fx.bundle_dir),
        AutoInjectStatus::PartiallyActive
    );
    match plan_launch(&fx.discord_dir, &[]) {
        LaunchPlan::Inject { phoenix_exe, .. } => {
            // Before self-heal the new version is unshimmed: the real exe.
            assert_eq!(phoenix_exe, new_phoenix);
        }
        other => panic!("expected inject plan, got {other:?}"),
    }

    // An official update also restored root Discord.exe to the official binary.
    fx.write_root(b"MZ official root v2");
    assert_eq!(
        auto_inject_status(&fx.bundle_dir),
        AutoInjectStatus::OverwrittenByOfficialUpdate
    );
    best_effort_self_heal(&fx.discord_dir, Some(&fx.bundle_dir));
    assert!(!self_heal_needed(&fx.discord_dir));
    assert_eq!(auto_inject_status(&fx.bundle_dir), AutoInjectStatus::Active);
    assert_eq!(fs::read(&fx.discord_dir.join("Discord.exe")).unwrap(), SHIM_BYTES_V1);
    assert_eq!(
        fs::read(fx.discord_dir.join(BACKUP_FILENAME)).unwrap(),
        b"MZ official root v2"
    );
    assert_eq!(fs::read(&new_phoenix).unwrap(), SHIM_BYTES_V1);
    assert_eq!(
        fs::read(new_phoenix.parent().unwrap().join(PHOENIX_BACKUP_FILENAME)).unwrap(),
        b"MZ-new-phoenix-runtime"
    );
    assert_eq!(fs::read(&new_app).unwrap(), SHIM_BYTES_V1);
    assert_eq!(
        fs::read(new_app.parent().unwrap().join(APP_UPDATER_BACKUP_FILENAME)).unwrap(),
        b"MZ-new-app-updater"
    );
    match plan_launch(&fx.discord_dir, &[]) {
        LaunchPlan::Inject { phoenix_exe, .. } => {
            assert_eq!(
                phoenix_exe,
                new_phoenix.parent().unwrap().join(PHOENIX_BACKUP_FILENAME)
            );
        }
        other => panic!("expected inject plan, got {other:?}"),
    }

    assert_eq!(
        uninstall_auto_inject(&fx.bundle_dir).unwrap(),
        UninstallOutcome::Restored
    );
    assert_eq!(
        fs::read(fx.discord_dir.join("Discord.exe")).unwrap(),
        b"MZ official root v2"
    );
    assert_eq!(fs::read(&new_phoenix).unwrap(), b"MZ-new-phoenix-runtime");
    assert_eq!(fs::read(&new_app).unwrap(), b"MZ-new-app-updater");
}

#[test]
fn migrates_legacy_pv_backup_to_discord_original() {
    let fx = Fixture::new("migrate_legacy");
    fx.write_bundle(SHIM_BYTES_V1);
    fx.write_settings("distribution = \"phoenix\"\n");
    let root_official = b"MZ official root launcher legacy";
    let phoenix_real = b"MZ-phoenix-runtime-legacy";
    fs::write(fx.discord_dir.join("Discord.exe"), SHIM_BYTES_V1).unwrap();
    fs::write(fx.discord_dir.join(LEGACY_BACKUP_FILENAME), root_official).unwrap();
    let phoenix_dir = fx.discord_dir.join("phoenix-2.0.101989");
    fs::create_dir_all(&phoenix_dir).unwrap();
    fs::write(phoenix_dir.join("Discord.exe"), SHIM_BYTES_V1).unwrap();
    fs::write(phoenix_dir.join(LEGACY_BACKUP_FILENAME), phoenix_real).unwrap();

    assert!(self_heal_needed(&fx.discord_dir));
    assert_eq!(
        phoenix_runtime_exe(&phoenix_dir),
        Some(phoenix_dir.join(LEGACY_BACKUP_FILENAME))
    );

    let outcome = install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap();
    assert_eq!(outcome, AutoInjectOutcome::Applied);
    assert!(!fx.discord_dir.join(LEGACY_BACKUP_FILENAME).exists());
    assert_eq!(
        fs::read(fx.discord_dir.join(BACKUP_FILENAME)).unwrap(),
        root_official
    );
    assert!(!phoenix_dir.join(LEGACY_BACKUP_FILENAME).exists());
    assert_eq!(
        fs::read(phoenix_dir.join(PHOENIX_BACKUP_FILENAME)).unwrap(),
        phoenix_real
    );
    assert!(!self_heal_needed(&fx.discord_dir));
    assert_eq!(auto_inject_status(&fx.bundle_dir), AutoInjectStatus::Active);
}

#[test]
fn status_reports_missing_child_backup() {
    let fx = Fixture::new("child_backup_missing");
    fx.write_bundle(SHIM_BYTES_V1);
    fx.write_settings("distribution = \"phoenix\"\n");
    fx.write_root(b"MZ official root v1");
    let phoenix_exe = fx.write_phoenix_with("2.0.100002", b"MZ-phoenix-runtime");
    install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap();
    fs::remove_file(phoenix_exe.parent().unwrap().join(PHOENIX_BACKUP_FILENAME)).unwrap();
    assert!(self_heal_needed(&fx.discord_dir));
    assert_eq!(
        auto_inject_status(&fx.bundle_dir),
        AutoInjectStatus::BackupMissing
    );
}

#[test]
fn uninstall_fails_closed_when_child_backup_missing_then_recovers() {
    let fx = Fixture::new("child_restore_failure");
    fx.write_bundle(SHIM_BYTES_V1);
    fx.write_settings("distribution = \"phoenix\"\n");
    fx.write_root(b"MZ official root v1");
    let phoenix_exe = fx.write_phoenix_with("2.0.100002", b"MZ-phoenix-runtime");
    let app_exe = fx.write_app("1.0.9999", b"MZ-app-updater");
    install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap();
    let phoenix_backup = phoenix_exe.parent().unwrap().join(PHOENIX_BACKUP_FILENAME);
    fs::remove_file(&phoenix_backup).unwrap();

    let err = uninstall_auto_inject(&fx.bundle_dir).unwrap_err();
    assert!(err.contains("could not restore all versioned launchers"));
    // Root stays shimmed and state stays so a retry can finish.
    assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), SHIM_BYTES_V1);
    assert!(state_path(&fx.bundle_dir).exists());
    assert_eq!(fs::read(&phoenix_exe).unwrap(), SHIM_BYTES_V1);

    // A child backup whose bytes do not match the recorded hash is refused.
    fs::write(&phoenix_backup, b"MZ-tampered-backup").unwrap();
    assert!(uninstall_auto_inject(&fx.bundle_dir).is_err());
    assert_eq!(fs::read(&phoenix_exe).unwrap(), SHIM_BYTES_V1);

    fs::write(&phoenix_backup, b"MZ-phoenix-runtime").unwrap();
    assert_eq!(
        uninstall_auto_inject(&fx.bundle_dir).unwrap(),
        UninstallOutcome::Restored
    );
    assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), b"MZ official root v1");
    assert_eq!(fs::read(&phoenix_exe).unwrap(), b"MZ-phoenix-runtime");
    assert_eq!(fs::read(&app_exe).unwrap(), b"MZ-app-updater");
    assert!(!state_path(&fx.bundle_dir).exists());
}

#[test]
fn uninstall_cleans_stale_child_backup_next_to_newer_official_exe() {
    let fx = Fixture::new("child_stale_backup");
    fx.write_bundle(SHIM_BYTES_V1);
    fx.write_settings("distribution = \"phoenix\"\n");
    fx.write_root(b"MZ official root v1");
    let phoenix_exe = fx.write_phoenix_with("2.0.100002", b"MZ-phoenix-runtime");
    install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap();
    // Official update replaces the versioned Diskord.exe but leaves our backup.
    fs::write(&phoenix_exe, b"MZ-newer-official-phoenix").unwrap();
    assert_eq!(
        uninstall_auto_inject(&fx.bundle_dir).unwrap(),
        UninstallOutcome::Restored
    );
    assert_eq!(fs::read(&phoenix_exe).unwrap(), b"MZ-newer-official-phoenix");
    assert!(!phoenix_exe.parent().unwrap().join(PHOENIX_BACKUP_FILENAME).exists());
    assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), b"MZ official root v1");
}

#[test]
fn uninstall_with_corrupt_state_restores_child_shims_too() {
    let fx = Fixture::new("corrupt_state_children");
    fx.write_bundle(SHIM_BYTES_V1);
    fx.write_settings("distribution = \"phoenix\"\n");
    fx.write_root(b"MZ official root v1");
    let phoenix_exe = fx.write_phoenix_with("2.0.100002", b"MZ-phoenix-runtime");
    let app_exe = fx.write_app("1.0.9999", b"MZ-app-updater");
    install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap();
    fs::write(state_path(&fx.bundle_dir), b"not json").unwrap();
    assert_eq!(
        auto_inject_status(&fx.bundle_dir),
        AutoInjectStatus::StateUnreadable
    );
    assert_eq!(
        uninstall_auto_inject(&fx.bundle_dir).unwrap(),
        UninstallOutcome::Restored
    );
    assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), b"MZ official root v1");
    assert_eq!(fs::read(&phoenix_exe).unwrap(), b"MZ-phoenix-runtime");
    assert_eq!(fs::read(&app_exe).unwrap(), b"MZ-app-updater");
    assert!(!state_path(&fx.bundle_dir).exists());
}

#[test]
fn reads_legacy_state_without_child_records() {
    let fx = Fixture::new("legacy_state");
    fx.write_bundle(SHIM_BYTES_V1);
    fx.write_settings("distribution = \"phoenix\"\n");
    fx.write_root(SHIM_BYTES_V1);
    fs::write(fx.discord_dir.join(BACKUP_FILENAME), b"MZ official root v1").unwrap();
    let legacy = serde_json::json!({
        "scheme": 1,
        "discord_dir": fx.discord_dir.to_string_lossy(),
        "backup": BACKUP_FILENAME,
        "official_sha256": sha256_bytes(b"MZ official root v1"),
        "official_size": b"MZ official root v1".len(),
        "shim_sha256": sha256_bytes(SHIM_BYTES_V1),
        "shim_size": SHIM_BYTES_V1.len(),
    });
    fs::write(state_path(&fx.bundle_dir), serde_json::to_vec(&legacy).unwrap()).unwrap();
    assert_eq!(auto_inject_status(&fx.bundle_dir), AutoInjectStatus::Active);
    assert_eq!(
        uninstall_auto_inject(&fx.bundle_dir).unwrap(),
        UninstallOutcome::Restored
    );
    assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), b"MZ official root v1");
}
