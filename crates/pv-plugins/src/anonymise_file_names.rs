//! AnonymiseFileNames — anonymises uploaded attachment filenames before Discord creates
//! upload URLs or message attachment metadata.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/anonymiseFileNames/index.tsx` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord patches `uploadFiles()` in the JS uploader and adds an action-bar toggle icon.
//! - On the network layer, we rewrite `filename` fields in `POST /channels/*/attachments`
//!   and `POST /channels/*/messages` JSON metadata.

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::Value;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static SEQ: AtomicU64 = AtomicU64::new(1);

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "anonymiseByDefault",
        description: "Whether to anonymise file names by default",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "method",
        description: "Anonymising method: random, consistent, or timestamp",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "randomisedLength",
        description: "Length of generated random filename when method=random",
        default: SettingValue::Integer(7),
    },
    SettingDef {
        key: "consistent",
        description: "Filename stem when method=consistent (default: image)",
        default: SettingValue::String(String::new()),
    },
];

static META: PluginMeta = PluginMeta {
    id: "anonymiseFileNames",
    name: "AnonymiseFileNames",
    description: "Anonymise uploaded file names",
    vencord_source: "../Vencord/src/plugins/anonymiseFileNames/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct AnonymiseFileNames;

/// Splits `"archive.tar.gz"` -> `("archive", ".tar.gz")`, `"photo.png"` -> `("photo", ".png")`.
pub fn split_extension(name: &str) -> (&str, &str) {
    if let Some(pos) = name.rfind(".tar.") {
        if pos > 0 && !name[pos + 5..].contains('.') && !name[pos + 5..].is_empty() {
            return (&name[..pos], &name[pos..]);
        }
    }
    if let Some(pos) = name.rfind('.') {
        if pos > 0 {
            return (&name[..pos], &name[pos..]);
        }
    }
    (name, "")
}

fn random_alnum(len: usize) -> String {
    // Matches upstream Vencord `anonymiseFileNames` random character set.
    const CHARS: &[u8] = b"0123456789bdfhjkmnpqrstvwxz";
    let mut seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0x9e37_79b9_7f4a_7c15, |d| d.as_nanos() as u64)
        ^ SEQ.fetch_add(1, Ordering::Relaxed).wrapping_mul(0x517c_c1b7_2722_0a95);
    let mut out = String::with_capacity(len);
    for _ in 0..len.max(1) {
        seed ^= seed >> 12;
        seed ^= seed << 25;
        seed ^= seed >> 27;
        let idx = ((seed.wrapping_mul(0x2545_f491_4f6c_dd1d)) as usize) % CHARS.len();
        out.push(CHARS[idx] as char);
    }
    out
}

pub fn anonymise_filename(original: &str, method: &str, rand_len: usize, consistent: &str) -> String {
    let (_, ext) = split_extension(original);
    let stem = match method {
        "consistent" => {
            if consistent.is_empty() {
                "image".to_string()
            } else {
                consistent.to_string()
            }
        }
        "timestamp" => {
            let ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_millis());
            ms.to_string()
        }
        _ => random_alnum(rand_len),
    };
    format!("{stem}{ext}")
}

fn rewrite_attachment_array(
    arr: &mut [Value],
    method: &str,
    rand_len: usize,
    consistent: &str,
) -> bool {
    let mut changed = false;
    for item in arr {
        if let Some(obj) = item.as_object_mut() {
            if let Some(Value::String(name)) = obj.get_mut("filename") {
                let next = anonymise_filename(name, method, rand_len, consistent);
                if next != *name {
                    *name = next;
                    changed = true;
                }
            }
        }
    }
    changed
}

fn is_upload_route(method: HttpMethod, route: &str) -> bool {
    method == HttpMethod::Post
        && (route_matches("/channels/*/attachments", route)
            || route_matches("/channels/*/messages", route))
}

impl Plugin for AnonymiseFileNames {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn setting_choices(&self, key: &str) -> &'static [&'static str] {
        match key {
            "method" => &["random", "consistent", "timestamp"],
            _ => &[],
        }
    }

    fn setting_range(&self, key: &str) -> Option<(i64, i64, i64)> {
        match key {
            "randomisedLength" => Some((1, 64, 1)),
            _ => None,
        }
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::RestRequest { method, route } if is_upload_route(*method, route)
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        if !host.get_bool("anonymiseByDefault", true) {
            return Verdict::Pass;
        }
        let Event::RestRequest {
            method,
            route,
            body: Some(body),
            ..
        } = event
        else {
            return Verdict::Pass;
        };
        if !is_upload_route(method, route) {
            return Verdict::Pass;
        }

        let method_str = host.get_str("method", "random").to_ascii_lowercase();
        let method_name = if method_str.is_empty() {
            "random"
        } else {
            method_str.as_str()
        };
        let rand_len = host.get_i64("randomisedLength", 7).clamp(1, 64) as usize;
        let consistent = host.get_str("consistent", "image");
        let consistent = if consistent.trim().is_empty() {
            "image"
        } else {
            consistent.trim()
        };

        let mut changed = false;
        if let Some(files) = body.get_mut("files").and_then(Value::as_array_mut) {
            if rewrite_attachment_array(files, method_name, rand_len, consistent) {
                changed = true;
            }
        }
        if let Some(atts) = body.get_mut("attachments").and_then(Value::as_array_mut) {
            if rewrite_attachment_array(atts, method_name, rand_len, consistent) {
                changed = true;
            }
        }

        if changed {
            Verdict::Changed
        } else {
            Verdict::Pass
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn preserves_tar_double_extensions() {
        assert_eq!(split_extension("backup.tar.gz"), ("backup", ".tar.gz"));
        assert_eq!(split_extension("photo.png"), ("photo", ".png"));
    }

    #[test]
    fn anonymises_attachments_in_post_attachments() {
        let mut cfg = Config::default();
        cfg.set_enabled("anonymiseFileNames", true);
        cfg.set_setting(
            "anonymiseFileNames",
            "method",
            SettingValue::String("consistent".into()),
        );
        cfg.set_setting(
            "anonymiseFileNames",
            "consistent",
            SettingValue::String("upload".into()),
        );

        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(AnonymiseFileNames)]);
        let mut body = Some(json!({
            "files": [
                { "id": "0", "filename": "secret_screenshot.png", "file_size": 1234 },
                { "id": "1", "filename": "logs.tar.gz", "file_size": 5678 }
            ]
        }));
        let out = chain.run_rest_request(
            &mut host,
            HttpMethod::Post,
            "/channels/123/attachments",
            None,
            &mut body,
        );
        assert_eq!(out, ChainOutcome::Changed);
        let b = body.unwrap();
        assert_eq!(b["files"][0]["filename"], "upload.png");
        assert_eq!(b["files"][1]["filename"], "upload.tar.gz");
    }
}
