//! Discord REST rate-limit bucket tracking and route normalization.

use super::*;

#[derive(Clone, Debug)]
struct BucketState {
    remaining: i64,
    reset_at: f64,
    bucket: Option<String>,
    scope: Option<String>,
    limit: Option<i64>,
}

impl Default for BucketState {
    fn default() -> Self {
        Self {
            remaining: 1,
            reset_at: 0.0,
            bucket: None,
            scope: None,
            limit: None,
        }
    }
}

#[derive(Default)]
struct LimiterInner {
    buckets: HashMap<String, BucketState>,
    hash_of_route: HashMap<String, String>,
    hash_blocked_until: HashMap<String, f64>,
    global_until: f64,
}

const MAX_RATE_LIMITER_ENTRIES: usize = 256;

impl LimiterInner {
    fn sweep_expired(&mut self, now: f64) {
        if self.buckets.len() <= MAX_RATE_LIMITER_ENTRIES
            && self.hash_of_route.len() <= MAX_RATE_LIMITER_ENTRIES
            && self.hash_blocked_until.len() <= MAX_RATE_LIMITER_ENTRIES
        {
            return;
        }
        self.buckets.retain(|_, st| st.reset_at > now);
        self.hash_blocked_until.retain(|_, until| *until > now);
        self.hash_of_route
            .retain(|route, hash| self.buckets.contains_key(route) || self.hash_blocked_until.contains_key(hash));
        // Hard cap if still oversized (e.g. long future reset times).
        while self.buckets.len() > MAX_RATE_LIMITER_ENTRIES {
            if let Some(k) = self.buckets.keys().next().cloned() {
                self.buckets.remove(&k);
                self.hash_of_route.remove(&k);
            } else {
                break;
            }
        }
        while self.hash_of_route.len() > MAX_RATE_LIMITER_ENTRIES {
            if let Some(k) = self.hash_of_route.keys().next().cloned() {
                self.hash_of_route.remove(&k);
            } else {
                break;
            }
        }
        while self.hash_blocked_until.len() > MAX_RATE_LIMITER_ENTRIES {
            if let Some(k) = self.hash_blocked_until.keys().next().cloned() {
                self.hash_blocked_until.remove(&k);
            } else {
                break;
            }
        }
    }
}

pub(super) fn unix_now_f64() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

pub struct RateLimiter {
    inner: Mutex<LimiterInner>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(LimiterInner::default()),
        }
    }

    /// Wait until this route may be called again (slices of at most 5s).
    pub fn acquire(&self, route_key: &str) {
        loop {
            let delay = {
                let Ok(inner) = self.inner.lock() else {
                    return;
                };
                let now = unix_now_f64();
                let mut delay = 0.0f64;
                if inner.global_until > now {
                    delay = inner.global_until - now;
                } else {
                    if let Some(state) = inner.buckets.get(route_key) {
                        if state.remaining <= 0 {
                            delay = delay.max(state.reset_at - now);
                        }
                    }
                    if let Some(hash) = inner.hash_of_route.get(route_key) {
                        if let Some(until) = inner.hash_blocked_until.get(hash) {
                            delay = delay.max(until - now);
                        }
                    }
                }
                delay
            };
            if delay <= 0.0 {
                return;
            }
            let slice = delay.clamp(0.0, 5.0) + 0.01;
            std::thread::sleep(Duration::from_secs_f64(slice * backoff_scale()));
        }
    }

    pub fn observe(&self, route_key: &str, headers: &HashMap<String, String>) {
        let now = unix_now_f64();
        let remaining = headers
            .get("x-ratelimit-remaining")
            .and_then(|v| v.trim().parse::<i64>().ok());
        let mut reset_at = headers
            .get("x-ratelimit-reset")
            .and_then(|v| v.trim().parse::<f64>().ok());
        let limit = headers
            .get("x-ratelimit-limit")
            .and_then(|v| v.trim().parse::<i64>().ok());
        let bucket = headers.get("x-ratelimit-bucket").cloned();
        let scope = headers.get("x-ratelimit-scope").cloned();
        if remaining.is_none() && reset_at.is_none() && bucket.is_none() {
            return;
        }
        if let Some(reset) = reset_at {
            if reset - now > 900.0 {
                reset_at = None;
            }
        }
        let Ok(mut inner) = self.inner.lock() else {
            return;
        };
        inner.sweep_expired(now);
        if let Some(b) = &bucket {
            inner
                .hash_of_route
                .insert(route_key.to_string(), b.clone());
        }
        let state = inner.buckets.entry(route_key.to_string()).or_default();
        if let Some(r) = remaining {
            state.remaining = r;
        }
        if let Some(r) = reset_at {
            state.reset_at = r;
        }
        if let Some(l) = limit {
            state.limit = Some(l);
        }
        if let Some(b) = &bucket {
            state.bucket = Some(b.clone());
        }
        if let Some(s) = scope {
            state.scope = Some(s);
        }
        if remaining.is_some_and(|r| r <= 0) && reset_at.is_some() {
            if let Some(b) = bucket {
                let entry = inner.hash_blocked_until.entry(b).or_insert(0.0);
                *entry = entry.max(reset_at.unwrap_or(0.0));
            }
        }
    }

    pub fn block(&self, route_key: &str, seconds: f64, bucket: Option<&str>) {
        let deadline = unix_now_f64() + seconds.max(0.0);
        let Ok(mut inner) = self.inner.lock() else {
            return;
        };
        let state = inner.buckets.entry(route_key.to_string()).or_default();
        state.remaining = 0;
        state.reset_at = state.reset_at.max(deadline);
        if let Some(b) = bucket {
            let entry = inner.hash_blocked_until.entry(b.to_string()).or_insert(0.0);
            *entry = entry.max(deadline);
        }
    }

    pub fn block_global(&self, seconds: f64) {
        let deadline = unix_now_f64() + seconds.max(0.0);
        if let Ok(mut inner) = self.inner.lock() {
            inner.global_until = inner.global_until.max(deadline);
        }
    }

    pub fn global_blocked_for(&self) -> f64 {
        let now = unix_now_f64();
        let until = self
            .inner
            .lock()
            .map(|i| i.global_until)
            .unwrap_or(0.0);
        round3((until - now).max(0.0))
    }

    pub fn snapshot(&self) -> Vec<Value> {
        let now = unix_now_f64();
        let Ok(inner) = self.inner.lock() else {
            return Vec::new();
        };
        let mut routes: Vec<&String> = inner.buckets.keys().collect();
        routes.sort();
        routes
            .into_iter()
            .map(|route| {
                let s = &inner.buckets[route];
                json!({
                    "route": route,
                    "remaining": s.remaining,
                    "reset_in": round3((s.reset_at - now).max(0.0)),
                    "limit": s.limit,
                    "bucket": s.bucket,
                    "scope": s.scope,
                })
            })
            .collect()
    }

    pub fn tracked_routes(&self) -> usize {
        self.inner.lock().map(|i| i.buckets.len()).unwrap_or(0)
    }

    pub fn reset(&self) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.buckets.clear();
            inner.hash_of_route.clear();
            inner.hash_blocked_until.clear();
            inner.global_until = 0.0;
        }
    }
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

static LIMITER: OnceLock<RateLimiter> = OnceLock::new();

pub fn limiter() -> &'static RateLimiter {
    LIMITER.get_or_init(RateLimiter::new)
}

/// Collapses 5-20 digit path segments to `:id` and `%`-encoded segments to
/// `:encoded`, matching `api_client.normalize_path`.
pub fn normalize_path(path: &str) -> String {
    path.split('/')
        .map(|seg| {
            if seg.len() >= 5 && seg.len() <= 20 && seg.bytes().all(|b| b.is_ascii_digit()) {
                ":id"
            } else if seg.starts_with('%') {
                ":encoded"
            } else {
                seg
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

pub fn route_key(method: &str, path: &str) -> String {
    format!("{} {}", method.to_uppercase(), normalize_path(path))
}
