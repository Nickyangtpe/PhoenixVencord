//! ClearURLs — strips tracking parameters, raw path-segment trackers, and
//! unwraps redirector links from URLs in outgoing messages.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/clearURLs/index.ts` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord fetches ClearURLs `data.min.json` from GitHub at startup and compiles JS RegExp rules.
//! - In Rust without network/regex dependencies, we embed a comprehensive built-in ClearURLs
//!   provider ruleset (query rules, `rawRules` path-segment rules, `exceptions`, and
//!   `redirections` unwrapping with percent-decoding) plus optional `customParams`.

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "customParams",
    description: "Extra comma-separated query parameter names to strip",
    default: SettingValue::String(String::new()),
}];

static META: PluginMeta = PluginMeta {
    id: "clearURLs",
    name: "ClearURLs",
    description: "Automatically removes tracking elements from URLs you send",
    vencord_source: "../Vencord/src/plugins/clearURLs/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct ClearUrls;

struct ProviderRule {
    hosts: &'static [&'static str],
    exceptions: &'static [&'static str],
    params: &'static [&'static str],
    param_prefixes: &'static [&'static str],
    redirect_params: &'static [&'static str],
    strip_amazon_ref: bool,
}

const PROVIDERS: &[ProviderRule] = &[
    ProviderRule {
        hosts: &["youtube.com", "youtu.be", "music.youtube.com"],
        exceptions: &["/redirect"],
        params: &["feature", "kw", "si", "pp", "ab_channel"],
        param_prefixes: &[],
        redirect_params: &[],
        strip_amazon_ref: false,
    },
    ProviderRule {
        hosts: &["youtube.com"],
        exceptions: &[],
        params: &[],
        param_prefixes: &[],
        redirect_params: &["q", "redir_token"],
        strip_amazon_ref: false,
    },
    ProviderRule {
        hosts: &[
            "amazon.com",
            "amazon.co.uk",
            "amazon.de",
            "amazon.fr",
            "amazon.co.jp",
            "amazon.ca",
            "amazon.com.au",
            "amazon.es",
            "amazon.it",
        ],
        exceptions: &[],
        params: &[
            "qid",
            "sr",
            "keywords",
            "dchild",
            "ref",
            "ref_",
            "pf_rd_r",
            "pf_rd_p",
            "pf_rd_m",
            "pf_rd_s",
            "pf_rd_t",
            "pf_rd_i",
            "pd_rd_r",
            "pd_rd_w",
            "pd_rd_wg",
            "psc",
            "linkCode",
            "tag",
            "linkId",
            "camp",
            "creative",
            "creativeASIN",
            "dib",
            "dib_tag",
            "sprefix",
            "crid",
            "content-id",
            "th",
        ],
        param_prefixes: &["pd_rd_", "pf_rd_"],
        redirect_params: &[],
        strip_amazon_ref: true,
    },
    ProviderRule {
        hosts: &["twitter.com", "x.com", "fxtwitter.com", "vxtwitter.com"],
        exceptions: &[],
        params: &["s", "t", "ref_src", "ref_url", "cxt"],
        param_prefixes: &[],
        redirect_params: &[],
        strip_amazon_ref: false,
    },
    ProviderRule {
        hosts: &["instagram.com"],
        exceptions: &[],
        params: &["igshid", "igsh", "img_index"],
        param_prefixes: &[],
        redirect_params: &[],
        strip_amazon_ref: false,
    },
    ProviderRule {
        hosts: &["facebook.com", "fb.com", "l.facebook.com", "lm.facebook.com"],
        exceptions: &[],
        params: &["fbclid", "mibextid", "ref", "fref", "hc_ref", "__tn__"],
        param_prefixes: &["__cft__", "__xts__"],
        redirect_params: &["u"],
        strip_amazon_ref: false,
    },
    ProviderRule {
        hosts: &["tiktok.com", "vm.tiktok.com", "vt.tiktok.com"],
        exceptions: &[],
        params: &[
            "_t",
            "_r",
            "is_from_webapp",
            "sender_device",
            "sender_web_id",
            "refer",
            "u_code",
            "checksum",
            "sec_uid",
            "sec_user_id",
            "tt_from",
            "share_app_id",
            "share_item_id",
        ],
        param_prefixes: &["share_"],
        redirect_params: &[],
        strip_amazon_ref: false,
    },
    ProviderRule {
        hosts: &["reddit.com", "old.reddit.com", "new.reddit.com", "out.reddit.com"],
        exceptions: &[],
        params: &[
            "$deep_link",
            "$original_url",
            "correlation_id",
            "ref_campaign",
            "ref_source",
            "share_id",
            "rdt",
        ],
        param_prefixes: &[],
        redirect_params: &["url"],
        strip_amazon_ref: false,
    },
    ProviderRule {
        hosts: &["open.spotify.com", "spotify.link"],
        exceptions: &[],
        params: &["si", "nd", "context", "dl_branch"],
        param_prefixes: &[],
        redirect_params: &[],
        strip_amazon_ref: false,
    },
    ProviderRule {
        hosts: &["google.com", "www.google.com"],
        exceptions: &[],
        params: &["ved", "ei", "gs_lcp", "sclient", "oq", "aqs", "sourceid", "sca_esv"],
        param_prefixes: &[],
        redirect_params: &["url", "q"],
        strip_amazon_ref: false,
    },
    ProviderRule {
        hosts: &["bing.com", "www.bing.com"],
        exceptions: &[],
        params: &["cvid", "qs", "sc", "sp", "pq", "sk", "ghsh", "ghacc", "ghpl", "FORM"],
        param_prefixes: &[],
        redirect_params: &["u"],
        strip_amazon_ref: false,
    },
    ProviderRule {
        hosts: &["steamcommunity.com", "store.steampowered.com"],
        exceptions: &[],
        params: &["snr", "curator_clanid"],
        param_prefixes: &[],
        redirect_params: &["url", "u"],
        strip_amazon_ref: false,
    },
    ProviderRule {
        hosts: &["aliexpress.com", "www.aliexpress.com"],
        exceptions: &[],
        params: &[
            "spm",
            "algo_pvid",
            "algo_exp_id",
            "pdp_npi",
            "curPageLogUid",
            "utparam-url",
            "aff_fcid",
            "aff_fsk",
            "aff_platform",
            "sk",
        ],
        param_prefixes: &["aff_"],
        redirect_params: &[],
        strip_amazon_ref: false,
    },
    ProviderRule {
        hosts: &["ebay.com", "www.ebay.com"],
        exceptions: &[],
        params: &["_trkparms", "_trksid", "_from", "amdata", "hash"],
        param_prefixes: &["mkcid", "mkevt", "mkrid", "campid", "toolid"],
        redirect_params: &[],
        strip_amazon_ref: false,
    },
    ProviderRule {
        hosts: &["linkedin.com", "www.linkedin.com"],
        exceptions: &[],
        params: &["trk", "trkInfo", "originalSubdomain", "lipi", "licu", "rcm"],
        param_prefixes: &[],
        redirect_params: &["url"],
        strip_amazon_ref: false,
    },
    ProviderRule {
        hosts: &["twitch.tv", "www.twitch.tv", "clips.twitch.tv"],
        exceptions: &[],
        params: &["tt_medium", "tt_content", "filter", "sort"],
        param_prefixes: &["tt_"],
        redirect_params: &[],
        strip_amazon_ref: false,
    },
];

const GLOBAL_TRACKING_PARAMS: &[&str] = &[
    "fbclid",
    "gclid",
    "dclid",
    "gbraid",
    "wbraid",
    "msclkid",
    "mc_cid",
    "mc_eid",
    "igshid",
    "igsh",
    "si",
    "yclid",
    "twclid",
    "ttclid",
    "sccid",
    "rb_clickid",
    "s_kwcid",
    "ref_src",
    "ref_url",
    "_hsenc",
    "_hsmi",
    "__hssc",
    "__hstc",
    "__hsfp",
    "hsctatracking",
    "vero_id",
    "vero_conv",
    "wickedid",
    "oly_anon_id",
    "oly_enc_id",
    "mkt_tok",
    "spm",
    "guccounter",
    "guce_referrer",
    "guce_referrer_sig",
    "_openstat",
];

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (
                (bytes[i + 1] as char).to_digit(16),
                (bytes[i + 2] as char).to_digit(16),
            ) {
                out.push(((hi << 4) | lo) as u8);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| input.to_string())
}

fn extract_host_and_path(without_frag: &str) -> (&str, &str) {
    let after_scheme = without_frag
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(without_frag);
    let authority_end = after_scheme.find(['/', '?']).unwrap_or(after_scheme.len());
    let authority = &after_scheme[..authority_end];
    let host = authority
        .rsplit('@')
        .next()
        .unwrap_or(authority)
        .split(':')
        .next()
        .unwrap_or(authority);
    let path = &after_scheme[authority_end..];
    (host, path)
}

fn host_matches(host: &str, pattern: &str) -> bool {
    let h = host.to_ascii_lowercase();
    let p = pattern.to_ascii_lowercase();
    h == p || h.ends_with(&format!(".{p}"))
}

fn strip_amazon_ref_segment(url: &str) -> String {
    if let Some(pos) = url.find("/ref=") {
        let after = &url[pos + 5..];
        let end = after.find(['/', '?', '#']).unwrap_or(after.len());
        let mut out = String::with_capacity(url.len());
        out.push_str(&url[..pos]);
        out.push_str(&after[end..]);
        return out;
    }
    url.to_string()
}

fn is_global_tracking_param(key: &str, custom: &[&str]) -> bool {
    let lower = key.to_ascii_lowercase();
    lower.starts_with("utm_")
        || GLOBAL_TRACKING_PARAMS.contains(&lower.as_str())
        || custom.iter().any(|c| c.eq_ignore_ascii_case(key))
}

pub fn clean_url_with_custom(raw: &str, custom_params: &[&str]) -> String {
    let mut current = raw.to_string();
    // Unwrap up to 2 levels of known redirector URLs (e.g. Google /url?q=..., Facebook l.php?u=...).
    for _ in 0..2 {
        let without_frag = current.split('#').next().unwrap_or(&current);
        let (host, path) = extract_host_and_path(without_frag);
        let Some((_, query)) = without_frag.split_once('?') else {
            break;
        };
        let mut redirected = None;
        for prov in PROVIDERS {
            if !prov.redirect_params.is_empty()
                && prov.hosts.iter().any(|h| host_matches(host, h))
                && (path.starts_with("/url")
                    || path.starts_with("/l.php")
                    || path.starts_with("/redirect")
                    || path.starts_with("/linkfilter")
                    || host.starts_with("out.")
                    || host.starts_with("l.")
                    || host.starts_with("lm."))
            {
                for pair in query.split('&') {
                    if let Some((k, v)) = pair.split_once('=') {
                        if prov.redirect_params.iter().any(|rk| rk.eq_ignore_ascii_case(k)) {
                            let decoded = percent_decode(v);
                            if decoded.starts_with("http://") || decoded.starts_with("https://") {
                                redirected = Some(decoded);
                                break;
                            }
                        }
                    }
                }
            }
            if redirected.is_some() {
                break;
            }
        }
        if let Some(next) = redirected {
            current = next;
        } else {
            break;
        }
    }

    let (without_frag, frag) = match current.split_once('#') {
        Some((before, f)) => (before, Some(f)),
        None => (current.as_str(), None),
    };
    let (host, path) = extract_host_and_path(without_frag);

    let matched_providers: Vec<&ProviderRule> = PROVIDERS
        .iter()
        .filter(|p| {
            p.hosts.iter().any(|h| host_matches(host, h))
                && !p.exceptions.iter().any(|ex| path.contains(ex))
        })
        .collect();

    let (base_raw, query_opt) = match without_frag.split_once('?') {
        Some((b, q)) => (b, Some(q)),
        None => (without_frag, None),
    };

    let base = if matched_providers.iter().any(|p| p.strip_amazon_ref) {
        strip_amazon_ref_segment(base_raw)
    } else {
        base_raw.to_string()
    };

    let mut out = String::with_capacity(current.len());
    out.push_str(&base);

    if let Some(query) = query_opt {
        let kept: Vec<&str> = query
            .split('&')
            .filter(|pair| {
                let key = pair.split('=').next().unwrap_or("");
                if key.is_empty() {
                    return false;
                }
                if is_global_tracking_param(key, custom_params) {
                    return false;
                }
                let lower = key.to_ascii_lowercase();
                for prov in &matched_providers {
                    if prov.params.iter().any(|p| p.eq_ignore_ascii_case(key)) {
                        return false;
                    }
                    if prov
                        .param_prefixes
                        .iter()
                        .any(|pref| lower.starts_with(&pref.to_ascii_lowercase()))
                    {
                        return false;
                    }
                }
                true
            })
            .collect();

        if !kept.is_empty() {
            out.push('?');
            out.push_str(&kept.join("&"));
        }
    }

    if let Some(f) = frag {
        out.push('#');
        out.push_str(f);
    }
    out
}

pub fn clean_url(raw: &str) -> String {
    clean_url_with_custom(raw, &[])
}

pub fn clean_message_urls_with_custom(content: &str, custom_params: &[&str]) -> String {
    let mut out = String::with_capacity(content.len());
    let mut i = 0;
    let bytes = content.as_bytes();

    while i < bytes.len() {
        let rest = &content[i..];
        if rest.starts_with("https://") || rest.starts_with("http://") {
            let mut end_rel = rest
                .find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\'' | ')' | ']'))
                .unwrap_or(rest.len());
            while end_rel > 0
                && matches!(
                    rest.as_bytes()[end_rel - 1],
                    b'.' | b',' | b';' | b':' | b'!' | b'?'
                )
            {
                end_rel -= 1;
            }
            let url = &rest[..end_rel];
            out.push_str(&clean_url_with_custom(url, custom_params));
            i += end_rel;
        } else {
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

pub fn clean_message_urls(content: &str) -> String {
    clean_message_urls_with_custom(content, &[])
}

fn is_message_mutation(method: HttpMethod, route: &str) -> bool {
    (method == HttpMethod::Post && route_matches("/channels/*/messages", route))
        || (method == HttpMethod::Patch && route_matches("/channels/*/messages/*", route))
}

impl Plugin for ClearUrls {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::RestRequest { method, route } if is_message_mutation(*method, route)
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::RestRequest {
            method,
            route,
            body,
            ..
        } = event
        else {
            return Verdict::Pass;
        };

        if !is_message_mutation(method, route) {
            return Verdict::Pass;
        }

        let Some(Value::Object(map)) = body.as_mut() else {
            return Verdict::Pass;
        };
        let Some(Value::String(content)) = map.get_mut("content") else {
            return Verdict::Pass;
        };

        let custom_raw = host.get_str("customParams", "");
        let custom: Vec<&str> = custom_raw
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();

        let cleaned = clean_message_urls_with_custom(content, &custom);
        if cleaned != *content {
            *content = cleaned;
            return Verdict::Changed;
        }
        Verdict::Pass
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn strips_tracking_params_while_keeping_functional_params() {
        assert_eq!(
            clean_url("https://youtu.be/dQw4w9WgXcQ?si=abc123&t=42&utm_source=share"),
            "https://youtu.be/dQw4w9WgXcQ?t=42"
        );
        assert_eq!(
            clean_url("https://example.com/page?fbclid=xyz#section"),
            "https://example.com/page#section"
        );
    }

    #[test]
    fn unwraps_redirector_and_strips_amazon_ref() {
        assert_eq!(
            clean_url("https://www.google.com/url?q=https%3A%2F%2Fexample.com%2Fitem%3Futm_medium%3Demail&sa=D"),
            "https://example.com/item"
        );
        assert_eq!(
            clean_url("https://www.amazon.com/dp/B08N5WRWNW/ref=sr_1_1?qid=123&th=1&psc=1"),
            "https://www.amazon.com/dp/B08N5WRWNW"
        );
    }

    #[test]
    fn cleans_urls_inside_outgoing_message_content() {
        let mut cfg = Config::default();
        cfg.set_enabled("clearURLs", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(ClearUrls)]);

        let mut body = Some(json!({
            "content": "look at https://x.com/user/status/1?s=20&t=xyz!"
        }));
        let out = chain.run_rest_request(
            &mut host,
            HttpMethod::Post,
            "/channels/123/messages",
            None,
            &mut body,
        );
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(
            body.unwrap()["content"],
            "look at https://x.com/user/status/1!"
        );
    }
}
