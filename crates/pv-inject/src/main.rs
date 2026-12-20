//! `pv-inject <exe> <dll> [-- arguments...]`
//!
//! Starts the given executable suspended (CREATE_SUSPENDED), writes the DLL path
//! into the new process, queues an APC on the target's main thread to call
//! LoadLibraryW on it, and resumes the thread. The technique is the same one
//! documented by Sunbird and PhoeCord for Phoenix (both GPL-compatible /
//! reference projects; see README).
//!
//! Starts an existing Discord Phoenix executable at its original path (or an
//! isolated `local/` test copy) by injecting the loader DLL. Both the portable
//! and installed PhoenixVencord editions use this launcher.

use std::env;
use std::ffi::{c_void, OsStr};
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::ptr::null_mut;

type Handle = *mut c_void;
type Bool = i32;

const CREATE_SUSPENDED: u32 = 0x0000_0004;
const MEM_COMMIT: u32 = 0x0000_1000;
const MEM_RESERVE: u32 = 0x0000_2000;
const PAGE_READWRITE: u32 = 0x0000_0004;

#[repr(C)]
struct StartupInfoW {
    cb: u32,
    lp_reserved: *mut u16,
    lp_desktop: *mut u16,
    lp_title: *mut u16,
    dw_x: u32,
    dw_y: u32,
    dw_x_size: u32,
    dw_y_size: u32,
    dw_x_count_chars: u32,
    dw_y_count_chars: u32,
    dw_fill_attribute: u32,
    dw_flags: u32,
    w_show_window: u16,
    cb_reserved2: u16,
    lp_reserved2: *mut u8,
    h_std_input: Handle,
    h_std_output: Handle,
    h_std_error: Handle,
}

impl Default for StartupInfoW {
    fn default() -> Self {
        Self {
            cb: std::mem::size_of::<StartupInfoW>() as u32,
            lp_reserved: null_mut(),
            lp_desktop: null_mut(),
            lp_title: null_mut(),
            dw_x: 0,
            dw_y: 0,
            dw_x_size: 0,
            dw_y_size: 0,
            dw_x_count_chars: 0,
            dw_y_count_chars: 0,
            dw_fill_attribute: 0,
            dw_flags: 0,
            w_show_window: 0,
            cb_reserved2: 0,
            lp_reserved2: null_mut(),
            h_std_input: null_mut(),
            h_std_output: null_mut(),
            h_std_error: null_mut(),
        }
    }
}

#[repr(C)]
struct ProcessInformation {
    h_process: Handle,
    h_thread: Handle,
    dw_process_id: u32,
    dw_thread_id: u32,
}

type ApcCallback = extern "system" fn(usize);

#[link(name = "kernel32")]
extern "system" {
    fn CreateProcessW(
        lp_application_name: *const u16,
        lp_command_line: *mut u16,
        lp_process_attributes: *mut c_void,
        lp_thread_attributes: *mut c_void,
        b_inherit_handles: Bool,
        dw_creation_flags: u32,
        lp_environment: *mut c_void,
        lp_current_directory: *const u16,
        lp_startup_info: *mut StartupInfoW,
        lp_process_information: *mut ProcessInformation,
    ) -> Bool;
    fn VirtualAllocEx(
        h_process: Handle,
        lp_address: *mut c_void,
        dw_size: usize,
        fl_allocation_type: u32,
        fl_protect: u32,
    ) -> *mut c_void;
    fn WriteProcessMemory(
        h_process: Handle,
        lp_base_address: *mut c_void,
        lp_buffer: *const c_void,
        n_size: usize,
        lp_number_of_bytes_written: *mut usize,
    ) -> Bool;
    fn QueueUserAPC(pfn_apc: ApcCallback, h_thread: Handle, dw_data: usize) -> u32;
    fn ResumeThread(h_thread: Handle) -> u32;
    fn CloseHandle(h_object: Handle) -> Bool;
    fn GetModuleHandleW(lp_module_name: *const u16) -> Handle;
    fn GetProcAddress(h_module: Handle, lp_proc_name: *const u8) -> *mut c_void;
    fn GetLastError() -> u32;
}

fn path_stack(exe: &std::path::Path) -> Vec<String> {
    use std::path::Component;
    let resolved = std::fs::canonicalize(exe).unwrap_or_else(|_| exe.to_path_buf());
    let mut stack: Vec<String> = Vec::new();
    for comp in resolved.components() {
        match comp {
            Component::Prefix(p) => {
                stack.push(format!("prefix:{}", p.as_os_str().to_string_lossy().to_ascii_lowercase()))
            }
            Component::RootDir => stack.push("root".into()),
            Component::CurDir => {}
            Component::ParentDir => {
                if stack.len() > 2 {
                    stack.pop();
                }
            }
            Component::Normal(s) => stack.push(s.to_string_lossy().to_ascii_lowercase()),
        }
    }
    stack
}

/// Isolated development/test copy under `PhoenixVencord\local\` (never the
/// official `%LOCALAPPDATA%\Discord\` directory).
fn is_isolated_local_exe(exe: &std::path::Path) -> bool {
    let stack = path_stack(exe);
    let under_local = stack
        .windows(2)
        .any(|w| w[0] == "phoenixvencord" && w[1] == "local");
    let under_official = stack
        .windows(3)
        .any(|w| w[0] == "appdata" && w[1] == "local" && w[2] == "discord");
    under_local && !under_official
}

/// Existing official Phoenix install at its original path:
/// `...\AppData\Local\Discord\phoenix-<version>\Discord.exe`, or the renamed
/// real Phoenix binary `Discord-original.exe` (or legacy `Discord.exe.pv-backup`)
/// placed there by the auto-inject versioned shim.
fn is_official_phoenix_exe(exe: &std::path::Path) -> bool {
    let stack = path_stack(exe);
    let n = stack.len();
    n >= 5
        && stack[n - 5] == "appdata"
        && stack[n - 4] == "local"
        && stack[n - 3] == "discord"
        && stack[n - 2].starts_with("phoenix-")
        && stack[n - 2].len() > "phoenix-".len()
        && matches!(
            stack[n - 1].as_str(),
            "discord.exe" | "discord-original.exe" | "discord.exe.pv-backup"
        )
}

fn is_allowed_phoenix_exe(exe: &std::path::Path) -> bool {
    is_isolated_local_exe(exe) || is_official_phoenix_exe(exe)
}

fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

fn quote_arg(s: &str) -> String {
    if !s.is_empty() && !s.chars().any(|c| c == ' ' || c == '\t' || c == '"') {
        return s.to_string();
    }
    let mut out = String::from("\"");
    let mut backslashes = 0usize;
    for c in s.chars() {
        if c == '\\' {
            backslashes += 1;
        } else if c == '"' {
            out.extend(std::iter::repeat('\\').take(backslashes * 2 + 1));
            out.push('"');
            backslashes = 0;
        } else {
            out.extend(std::iter::repeat('\\').take(backslashes));
            backslashes = 0;
            out.push(c);
        }
    }
    out.extend(std::iter::repeat('\\').take(backslashes * 2));
    out.push('"');
    out
}

fn last_error(context: &str) -> io::Error {
    let code = unsafe { GetLastError() };
    io::Error::new(
        io::ErrorKind::Other,
        format!("{context} failed (Win32 error {code})"),
    )
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: pv-inject <exe> <dll> [-- arguments...]");
        std::process::exit(2);
    }
    let exe = &args[0];
    let dll = &args[1];
    if !is_allowed_phoenix_exe(std::path::Path::new(exe)) {
        eprintln!(
            "refusing to inject unsupported executable: {exe}\nExpected an existing %LOCALAPPDATA%\\Discord\\phoenix-*\\Discord.exe (or Discord-original.exe) install or an isolated PhoenixVencord\\local\\ copy."
        );
        std::process::exit(1);
    }
    if !std::path::Path::new(dll).is_file() {
        eprintln!("loader DLL not found: {dll}");
        std::process::exit(1);
    }
    let child_args: Vec<String> = match args.iter().position(|a| a == "--") {
        Some(i) => args[i + 1..].to_vec(),
        None => Vec::new(),
    };

    let exe_wide = wide(OsStr::new(exe));
    let dll_wide = wide(OsStr::new(dll));

    let mut cmdline = format!("{}", quote_arg(exe));
    for a in &child_args {
        cmdline.push(' ');
        cmdline.push_str(&quote_arg(a));
    }
    let mut cmdline_wide: Vec<u16> = cmdline.encode_utf16().chain(std::iter::once(0)).collect();

    // Log path can be carried to the DLL through the inherited environment.
    // The caller sets PV_LOG before starting this process.

    let mut si = StartupInfoW::default();
    let mut pi = ProcessInformation {
        h_process: null_mut(),
        h_thread: null_mut(),
        dw_process_id: 0,
        dw_thread_id: 0,
    };

    let ok = unsafe {
        CreateProcessW(
            exe_wide.as_ptr(),
            cmdline_wide.as_mut_ptr(),
            null_mut(),
            null_mut(),
            0,
            CREATE_SUSPENDED,
            null_mut(),
            null_mut(),
            &mut si,
            &mut pi,
        )
    };
    if ok == 0 {
        eprintln!("CreateProcessW failed: {}", last_error("CreateProcessW"));
        std::process::exit(1);
    }

    let dll_bytes = dll_wide.len() * std::mem::size_of::<u16>();
    let remote = unsafe {
        VirtualAllocEx(
            pi.h_process,
            null_mut(),
            dll_bytes,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
        )
    };
    if remote.is_null() {
        eprintln!("VirtualAllocEx failed: {}", last_error("VirtualAllocEx"));
        cleanup(&pi, false);
        std::process::exit(1);
    }

    let mut written = 0usize;
    let ok = unsafe {
        WriteProcessMemory(
            pi.h_process,
            remote,
            dll_wide.as_ptr().cast(),
            dll_bytes,
            &mut written,
        )
    };
    if ok == 0 || written != dll_bytes {
        eprintln!("WriteProcessMemory failed: {}", last_error("WriteProcessMemory"));
        cleanup(&pi, true);
        std::process::exit(1);
    }

    let kernel32 = unsafe { GetModuleHandleW(wide(OsStr::new("kernel32.dll")).as_ptr()) };
    let load_library_w = unsafe { GetProcAddress(kernel32, b"LoadLibraryW\0".as_ptr()) };
    if load_library_w.is_null() {
        eprintln!("GetProcAddress(LoadLibraryW) failed: {}", last_error("GetProcAddress"));
        cleanup(&pi, true);
        std::process::exit(1);
    }
    let apc: ApcCallback = unsafe { std::mem::transmute(load_library_w) };

    let queued = unsafe { QueueUserAPC(apc, pi.h_thread, remote as usize) };
    if queued == 0 {
        eprintln!("QueueUserAPC failed: {}", last_error("QueueUserAPC"));
        cleanup(&pi, true);
        std::process::exit(1);
    }

    if unsafe { ResumeThread(pi.h_thread) } == u32::MAX {
        eprintln!("ResumeThread failed: {}", last_error("ResumeThread"));
        cleanup(&pi, true);
        std::process::exit(1);
    }

    println!("pid={}", pi.dw_process_id);
    unsafe {
        CloseHandle(pi.h_thread);
        CloseHandle(pi.h_process);
    }
}

fn cleanup(pi: &ProcessInformation, terminate: bool) {
    if terminate {
        #[link(name = "kernel32")]
        extern "system" {
            fn TerminateProcess(h_process: Handle, u_exit_code: u32) -> Bool;
        }
        unsafe {
            TerminateProcess(pi.h_process, 1);
        }
    }
    unsafe {
        CloseHandle(pi.h_thread);
        CloseHandle(pi.h_process);
    }
}

#[cfg(test)]
mod tests {
    use super::{is_allowed_phoenix_exe, is_isolated_local_exe};
    use std::path::Path;

    #[test]
    fn isolation_guard_rejects_official_and_parent_escape() {
        assert!(is_isolated_local_exe(Path::new(
            r"C:\Users\Test\Downloads\Vencord\PhoenixVencord\local\phoenix-2.0.101652\Discord.exe"
        )));
        assert!(!is_isolated_local_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101652\Discord.exe"
        )));
        assert!(!is_isolated_local_exe(Path::new(
            r"C:\Users\Test\Downloads\Vencord\PhoenixVencord\local\..\..\AppData\Local\Discord\phoenix-2.0.101652\Discord.exe"
        )));
    }

    #[test]
    fn product_guard_accepts_existing_official_phoenix_only() {
        assert!(is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101989\Discord.exe"
        )));
        assert!(is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101989\Discord-original.exe"
        )));
        assert!(is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101989\Discord.exe.pv-backup"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101989\other-original.exe"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101989\other.exe.pv-backup"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\app-1.0.9275\Discord-original.exe"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\app-1.0.9275\Discord.exe.pv-backup"
        )));
        assert!(is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\Downloads\Vencord\PhoenixVencord\local\phoenix-2.0.101652\Discord.exe"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\app-1.0.9275\Discord.exe"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\Discord.exe"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\Downloads\other\Discord.exe"
        )));
    }
}
