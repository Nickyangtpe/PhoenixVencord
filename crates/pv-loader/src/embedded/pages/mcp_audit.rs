//! MCP Audit & Catalog sub-tab builder.

use super::{
    build_styled_button, compact_json, label_text, styled_text, BG_CARD_ALT, BG_INPUT,
    BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY,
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
                log_rows.push(label_text(b, "No audit entries recorded yet.", 12.0, TEXT_MUTED));
            } else {
                for row in audit_rows.iter().rev() {
                    let ts = row.get("ts").and_then(Value::as_str).unwrap_or("");
                    let short_ts = ts.get(11..19).unwrap_or(ts);
                    let event = row.get("event").and_then(Value::as_str).unwrap_or("event");
                    let mut rest = row.clone();
                    if let Some(obj) = rest.as_object_mut() {
                        obj.remove("ts");
                        obj.remove("event");
                    }
                    log_rows.push(styled_text(
                        b,
                        SharedString::from_owned(format!(
                            "{short_ts}  {event}  {}",
                            compact_json(&rest, 110)
                        )),
                        11.0,
                        TEXT_PRIMARY,
                    ));
                }
            }
            let mut log_box_st = Style::column();
            log_box_st.gap = Some(4.0);
            log_box_st.padding = Some([10.0, 12.0, 10.0, 12.0]);
            log_box_st.radius = Some(6.0);
            log_box_st.background = Some(BG_INPUT);
            log_box_st.border = Some((1.0, BORDER_SUBTLE));
            let log_box = b.div_box(Some(true), Some(&log_box_st), None, log_rows);
            let audit_card = build_mcp_section(
                b,
                "Audit Log (Redacted, Newest First)",
                None,
                vec![
                    log_box,
                    build_styled_button(
                        b,
                        "Clear Audit Log",
                        KEY_MCP_CLEAR_AUDIT,
                        "pv_mcp_clr_aud",
                        BG_CARD_ALT,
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
                st.background = Some(BG_INPUT);
                st.border = Some((1.0, BORDER_SUBTLE));
                let txt = styled_text(b, SharedString::from_owned(label), 12.0, TEXT_PRIMARY);
                b.div_box(Some(false), Some(&st), None, vec![txt])
            };
            let risk_pills = b.div_box(
                Some(false),
                Some(&risk_row_st),
                None,
                vec![
                    muted_pill(format!("Read {}", by_risk["read"].as_u64().unwrap_or(0))),
                    muted_pill(format!("Write {}", by_risk["write"].as_u64().unwrap_or(0))),
                    muted_pill(format!("Admin {}", by_risk["admin"].as_u64().unwrap_or(0))),
                    muted_pill(format!(
                        "Destructive {}",
                        by_risk["destructive"].as_u64().unwrap_or(0)
                    )),
                    muted_pill(format!(
                        "Sensitive {}",
                        by_risk["sensitive"].as_u64().unwrap_or(0)
                    )),
                ],
            );
            let categories: Vec<String> = reg["by_category"]
                .as_object()
                .map(|m| {
                    m.iter()
                        .take(10)
                        .map(|(k, v)| format!("{k}: {}", v.as_u64().unwrap_or(0)))
                        .collect()
                })
                .unwrap_or_default();
            let catalog_card = build_mcp_section(
                b,
                "Catalog & Registry Breakdown",
                None,
                vec![
                    risk_pills,
                    styled_text(
                        b,
                        SharedString::from_owned(format!(
                            "Registry ({} total): {} implemented · {} documented · {} unsupported",
                            reg["total"].as_u64().unwrap_or(0),
                            reg_status["implemented"].as_u64().unwrap_or(0),
                            reg_status["documented"].as_u64().unwrap_or(0),
                            reg_status["unsupported"].as_u64().unwrap_or(0),
                        )),
                        12.0,
                        TEXT_PRIMARY,
                    ),
                    styled_text(
                        b,
                        SharedString::from_owned(format!(
                            "Top categories: {}",
                            if categories.is_empty() { "none".to_string() } else { categories.join(" · ") }
                        )),
                        11.0,
                        TEXT_MUTED,
                    ),
                ],
            );

            let mut col_st = Style::column();
            col_st.gap = Some(10.0);
            b.div_box(Some(true), Some(&col_st), None, vec![audit_card, catalog_card])
}
