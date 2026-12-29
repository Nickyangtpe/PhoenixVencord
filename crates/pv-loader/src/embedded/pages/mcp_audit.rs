//! MCP Audit & Catalog sub-tab builder.

use super::{
    build_styled_button, compact_json, label_text, styled_text, bg_card_alt, bg_input,
    border_subtle, text_muted, text_primary,
};
use super::mcp::build_mcp_section;
use crate::embedded::gpui::{AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::style::{Style, ALIGN_CENTER};
use serde_json::Value;

pub(super) unsafe fn build_audit_tab(
    b: &Builders,
    audit_rows: &[Value],
    by_risk: &Value,
    reg: &Value,
    reg_status: &Value,
) -> AnySlot {
            let mut log_rows: Vec<AnySlot> = Vec::new();
            if audit_rows.is_empty() {
                log_rows.push(label_text(b, crate::embedded::i18n::tr_mcp_no_audit_entries(), 12.0, text_muted()));
            } else {
                for row in audit_rows.iter().rev() {
                    let ts = row.get("ts").and_then(Value::as_str).unwrap_or("");
                    let short_ts = ts.get(11..19).unwrap_or(ts);
                    let event = row.get("event").and_then(Value::as_str).unwrap_or("event");
                    let event_label = crate::embedded::i18n::tr_mcp_audit_event(event);
                    let mut rest = row.clone();
                    if let Some(obj) = rest.as_object_mut() {
                        obj.remove("ts");
                        obj.remove("event");
                    }
                    log_rows.push(styled_text(
                        b,
                        SharedString::from_owned(format!(
                            "{short_ts}  {event_label}  {}",
                            compact_json(&rest, 110)
                        )),
                        11.0,
                        text_primary(),
                    ));
                }
            }
            let mut log_box_st = Style::column();
            log_box_st.gap = Some(4.0);
            log_box_st.padding = Some([10.0, 12.0, 10.0, 12.0]);
            log_box_st.radius = Some(6.0);
            log_box_st.background = Some(bg_input());
            log_box_st.border = Some((1.0, border_subtle()));
            let log_box = b.div_box(Some(true), Some(&log_box_st), None, log_rows);
            let audit_card = build_mcp_section(
                b,
                crate::embedded::i18n::tr_mcp_audit_log_title(),
                None,
                vec![
                    log_box,
                    build_styled_button(
                        b,
                        crate::embedded::i18n::tr_clear(),
                        KEY_MCP_CLEAR_AUDIT,
                        "pv_mcp_clr_aud",
                        bg_card_alt(),
                    ),
                ],
            );

            let mut risk_row_st = Style::row();
            risk_row_st.wrap = true;
            risk_row_st.gap = Some(6.0);
            let muted_pill = |label: String| -> AnySlot {
                let mut st = Style::row();
                st.align = Some(ALIGN_CENTER);
                st.padding = Some([4.0, 10.0, 4.0, 10.0]);
                st.radius = Some(6.0);
                st.background = Some(bg_input());
                st.border = Some((1.0, border_subtle()));
                let txt = styled_text(b, SharedString::from_owned(label), 12.0, text_primary());
                b.div_box(Some(false), Some(&st), None, vec![txt])
            };
            let risk_pills = b.div_box(
                Some(false),
                Some(&risk_row_st),
                None,
                vec![
                    muted_pill(crate::embedded::i18n::tr_mcp_risk_read(by_risk["read"].as_u64().unwrap_or(0))),
                    muted_pill(crate::embedded::i18n::tr_mcp_risk_write(by_risk["write"].as_u64().unwrap_or(0))),
                    muted_pill(crate::embedded::i18n::tr_mcp_risk_admin(by_risk["admin"].as_u64().unwrap_or(0))),
                    muted_pill(crate::embedded::i18n::tr_mcp_risk_destructive(
                        by_risk["destructive"].as_u64().unwrap_or(0),
                    )),
                    muted_pill(crate::embedded::i18n::tr_mcp_risk_sensitive(
                        by_risk["sensitive"].as_u64().unwrap_or(0),
                    )),
                ],
            );
            let categories: Vec<String> = reg["by_category"]
                .as_object()
                .map(|m| {
                    m.iter()
                        .take(10)
                        .map(|(k, v)| format!("{}: {}", crate::embedded::i18n::tr_mcp_category(k), v.as_u64().unwrap_or(0)))
                        .collect()
                })
                .unwrap_or_default();
            let top_cats = if categories.is_empty() { crate::embedded::i18n::tr_mcp_none().to_string() } else { categories.join(" · ") };
            let catalog_card = build_mcp_section(
                b,
                crate::embedded::i18n::tr_mcp_catalog_breakdown(),
                None,
                vec![
                    risk_pills,
                    styled_text(
                        b,
                        SharedString::from_owned(crate::embedded::i18n::tr_mcp_registry_stats(
                            reg["total"].as_u64().unwrap_or(0) as usize,
                            reg_status["implemented"].as_u64().unwrap_or(0) as usize,
                            reg_status["documented"].as_u64().unwrap_or(0) as usize,
                            reg_status["unsupported"].as_u64().unwrap_or(0) as usize,
                        )),
                        12.0,
                        text_primary(),
                    ),
                    styled_text(
                        b,
                        SharedString::from_owned(crate::embedded::i18n::tr_mcp_top_categories(&top_cats)),
                        11.0,
                        text_muted(),
                    ),
                ],
            );

            let mut col_st = Style::column();
            col_st.gap = Some(10.0);
            b.div_box(Some(true), Some(&col_st), None, vec![audit_card, catalog_card])
}
