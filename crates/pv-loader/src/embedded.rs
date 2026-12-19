//! Embedded native GPUI settings for Discord Phoenix 2.0.101652.
//!
//! PhoenixVencord implementation, designed from the observed ABI/layout facts
//! in `docs/technical/embedded-gpui-settings-2.0.101652.md` and
//! `local/notes/embedded-ui-2.0.101652.md`. Upstream Vencord
//! (`../Vencord/src/plugins/_core/settings.tsx`, GPL-3.0-or-later) defines the
//! sidebar/pages behaviour this module is meant to reproduce.
//!
//! Status: style writer only. Hook installation, stubs, sidebar extension,
//! page replacement, click and switch handlers are not implemented yet.

// WIP module: the style writer is only used by tests until the hook module
// lands, so keep the release build warning-free in the meantime.
#![allow(dead_code)]

pub mod style;
