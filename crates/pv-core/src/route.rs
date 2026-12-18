//! URL route normalization and glob matching for Discord REST endpoints.

/// Strips scheme, host, query, fragment, and `/api(/vN)` prefix.
///
/// Example: `https://discord.com/api/v9/channels/123/typing?a=1` -> `/channels/123/typing`.
pub fn normalize_route(url: &str) -> String {
    let without_scheme = url.split_once("://").map_or(url, |(_, rest)| rest);
    let path = if url.contains("://") {
        without_scheme.find('/').map_or("/", |i| &without_scheme[i..])
    } else if without_scheme.starts_with('/') {
        without_scheme
    } else {
        without_scheme.find('/').map_or("/", |i| &without_scheme[i..])
    };
    let path = path.split(['?', '#']).next().unwrap_or("/");
    let path = path.strip_prefix("/api").unwrap_or(path);
    let path = match path.strip_prefix("/v") {
        Some(rest) => {
            let ver_end = rest.find('/').unwrap_or(rest.len());
            let ver = &rest[..ver_end];
            if !ver.is_empty() && ver.bytes().all(|b| b.is_ascii_digit()) {
                if ver_end == rest.len() {
                    "/"
                } else {
                    &rest[ver_end..]
                }
            } else {
                path
            }
        }
        None => path,
    };
    if path.is_empty() {
        "/".to_string()
    } else {
        path.to_string()
    }
}

/// Returns the query string without `#fragment`, if non-empty.
pub fn split_query(url: &str) -> Option<&str> {
    let no_frag = url.split('#').next().unwrap_or(url);
    let (_, q) = no_frag.split_once('?')?;
    if q.is_empty() { None } else { Some(q) }
}

/// Simple wildcard matcher supporting `*` (any sequence of chars, including `/`)
/// and `?` (single char).
pub fn route_matches(pattern: &str, value: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let v: Vec<char> = value.chars().collect();
    let mut dp = vec![vec![false; v.len() + 1]; p.len() + 1];
    dp[0][0] = true;
    for i in 1..=p.len() {
        if p[i - 1] == '*' {
            dp[i][0] = dp[i - 1][0];
        }
    }
    for i in 1..=p.len() {
        for j in 1..=v.len() {
            dp[i][j] = match p[i - 1] {
                '*' => dp[i - 1][j] || dp[i][j - 1],
                '?' => dp[i - 1][j - 1],
                c => dp[i - 1][j - 1] && c == v[j - 1],
            };
        }
    }
    dp[p.len()][v.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_full_and_relative_urls() {
        assert_eq!(
            normalize_route("https://discord.com/api/v9/channels/123/typing?foo=1"),
            "/channels/123/typing"
        );
        assert_eq!(normalize_route("/api/v10/science"), "/science");
        assert_eq!(normalize_route("/error-reporting-proxy/web"), "/error-reporting-proxy/web");
        assert_eq!(normalize_route("https://discord.com/api/v9"), "/");
    }

    #[test]
    fn extracts_query() {
        assert_eq!(split_query("https://discord.com/api/v9/gifs/search?q=cat#top"), Some("q=cat"));
        assert_eq!(split_query("https://discord.com/api/v9/science?"), None);
        assert_eq!(split_query("/science"), None);
    }

    #[test]
    fn matches_globs() {
        assert!(route_matches("/channels/*/messages", "/channels/12345/messages"));
        assert!(route_matches("/channels/*/messages*", "/channels/12345/messages/999"));
        assert!(!route_matches("/channels/*/typing", "/channels/12345/messages"));
    }
}
