//! Localized display titles for all 257 MCP catalog tools across 10 languages.
//!
//! English (`Lang::En`) uses `ToolDef::display_title()` directly as fallback.
//! Columns in `ENTRIES` are `[zh_tw, zh_cn, ja, ko, de, fr, es, pt_br, ru]`.

use pv_core::Lang;

#[path = "mcp_tool_titles_a.rs"]
mod part_a;
#[path = "mcp_tool_titles_b.rs"]
mod part_b;

pub(super) type ToolTitleRow = (&'static str, [&'static str; 9]);

fn lang_slot(lang: Lang) -> Option<usize> {
    match lang {
        Lang::En => None,
        Lang::ZhTw => Some(0),
        Lang::ZhCn => Some(1),
        Lang::Ja => Some(2),
        Lang::Ko => Some(3),
        Lang::De => Some(4),
        Lang::Fr => Some(5),
        Lang::Es => Some(6),
        Lang::PtBr => Some(7),
        Lang::Ru => Some(8),
    }
}

fn lookup_row(name: &str) -> Option<&'static [&'static str; 9]> {
    for (k, v) in part_a::ENTRIES.iter().chain(part_b::ENTRIES.iter()) {
        if *k == name {
            return Some(v);
        }
    }
    None
}

/// Return the localized display title for an MCP tool, falling back to `fallback`.
pub fn tr_mcp_tool_title(name: &str, fallback: &str) -> String {
    let Some(slot) = lang_slot(pv_core::current_lang()) else {
        return fallback.to_string();
    };
    match lookup_row(name) {
        Some(row) => row[slot].to_string(),
        None => fallback.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_catalog_tools_have_translations() {
        let cats = crate::embedded::mcp::catalog_categories();
        let mut missing = Vec::new();
        for (_, tools) in cats {
            for tool in tools {
                if lookup_row(&tool.name).is_none() {
                    missing.push(tool.name.clone());
                }
            }
        }
        assert!(
            missing.is_empty(),
            "Missing localized titles for {} MCP tools: {:?}",
            missing.len(),
            missing
        );
    }
}
