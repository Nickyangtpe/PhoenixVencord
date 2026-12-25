//! Minimal WinHTTP FFI bindings for MCP Discord REST requests.

use std::ffi::c_void;

pub type Handle = *mut c_void;

pub const WINHTTP_ACCESS_TYPE_DEFAULT_PROXY: u32 = 0;
pub const WINHTTP_ACCESS_TYPE_NO_PROXY: u32 = 1;
pub const WINHTTP_OPTION_DISABLE_FEATURE: u32 = 63;
pub const WINHTTP_DISABLE_COOKIES: u32 = 1;
pub const WINHTTP_OPTION_REDIRECT_POLICY: u32 = 88;
pub const WINHTTP_OPTION_REDIRECT_POLICY_NEVER: u32 = 0;
pub const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
pub const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
pub const WINHTTP_QUERY_RAW_HEADERS_CRLF: u32 = 22;
pub const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;
pub const WINHTTP_ADDREQ_FLAG_ADD: u32 = 0x2000_0000;
pub const WINHTTP_ADDREQ_FLAG_REPLACE: u32 = 0x8000_0000;

#[link(name = "winhttp")]
extern "system" {
    pub fn WinHttpOpen(
        psz_agent_w: *const u16,
        dw_access_type: u32,
        psz_proxy_w: *const u16,
        psz_proxy_bypass_w: *const u16,
        dw_flags: u32,
    ) -> Handle;
    pub fn WinHttpConnect(
        h_session: Handle,
        psz_server_name: *const u16,
        n_server_port: u16,
        dw_reserved: u32,
    ) -> Handle;
    pub fn WinHttpOpenRequest(
        h_connect: Handle,
        psz_verb: *const u16,
        psz_object_name: *const u16,
        psz_version: *const u16,
        psz_referrer: *const u16,
        accept_types: *const *const u16,
        dw_flags: u32,
    ) -> Handle;
    pub fn WinHttpSetOption(
        h_internet: Handle,
        dw_option: u32,
        lp_buffer: *mut c_void,
        dw_buffer_length: u32,
    ) -> i32;
    pub fn WinHttpSetTimeouts(
        h_internet: Handle,
        resolve_timeout: i32,
        connect_timeout: i32,
        send_timeout: i32,
        receive_timeout: i32,
    ) -> i32;
    pub fn WinHttpAddRequestHeaders(
        h_request: Handle,
        lpsz_headers: *const u16,
        dw_headers_length: u32,
        dw_modifiers: u32,
    ) -> i32;
    pub fn WinHttpSendRequest(
        h_request: Handle,
        lpsz_headers: *const u16,
        dw_headers_length: u32,
        lp_optional: *const c_void,
        dw_optional_length: u32,
        dw_total_length: u32,
        dw_context: usize,
    ) -> i32;
    pub fn WinHttpReceiveResponse(h_request: Handle, lp_reserved: *mut c_void) -> i32;
    pub fn WinHttpQueryHeaders(
        h_request: Handle,
        dw_info_level: u32,
        pwsz_name: *const u16,
        lp_buffer: *mut c_void,
        lpdw_buffer_length: *mut u32,
        lpdw_index: *mut u32,
    ) -> i32;
    pub fn WinHttpQueryDataAvailable(
        h_request: Handle,
        lpdw_number_of_bytes_available: *mut u32,
    ) -> i32;
    pub fn WinHttpReadData(
        h_request: Handle,
        lp_buffer: *mut c_void,
        dw_number_of_bytes_to_read: u32,
        lpdw_number_of_bytes_read: *mut u32,
    ) -> i32;
    pub fn WinHttpCloseHandle(h_internet: Handle) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetLastError() -> u32;
}
