//! Reusable custom GPUI UI primitives shared by settings pages and modals.
//!
//! Organized into focused submodules so callers can import ready-made UI
//! components directly instead of re-implementing styles per page:
//! - `tokens`: shared palette and typography constants
//! - `text`: styled labels, badges, status tags, and dividers
//! - `controls`: checkboxes, buttons, pills, option rows, and segmented tabs
//! - `layout`: cards, sections, notice banners, subview nav bars, and 2-column grids

pub mod controls;
pub mod layout;
pub mod text;
pub mod tokens;

pub use controls::{button, checkbox, icon_button, icon_only_button, option_row, preset_pill, step_icon_button, SegmentedTab};
pub use layout::{card, equal_grid_2col, notice_banner, section_card, subview_nav_bar};
pub use text::{badge, divider, label_text, label_text_bold, label_text_semibold, status_tag, text_styled};
