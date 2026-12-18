//! Network and Gateway event types passed through the plugin chain.

use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Other,
}

impl HttpMethod {
    pub fn from_str_lossy(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "GET" => Self::Get,
            "POST" => Self::Post,
            "PUT" => Self::Put,
            "PATCH" => Self::Patch,
            "DELETE" => Self::Delete,
            _ => Self::Other,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
            Self::Other => "OTHER",
        }
    }
}

/// Lightweight descriptor used by [`crate::Plugin::wants`] before decoding bodies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind<'a> {
    RestRequest { method: HttpMethod, route: &'a str },
    RestResponse { method: HttpMethod, route: &'a str, status: u16 },
    GatewayDispatch { event_name: &'a str },
    GatewaySend { op: u8 },
}

/// Full mutable event handed to [`crate::Plugin::on_event`].
#[derive(Debug)]
pub enum Event<'a> {
    RestRequest {
        method: HttpMethod,
        route: &'a str,
        query: Option<&'a str>,
        body: &'a mut Option<Value>,
    },
    RestResponse {
        method: HttpMethod,
        route: &'a str,
        status: u16,
        body: &'a mut Option<Value>,
    },
    /// Server -> Client dispatch (`op == 0`). `d` is the mutable payload object.
    GatewayDispatch {
        event_name: &'a str,
        d: &'a mut Value,
    },
    /// Client -> Server gateway frame (`{"op": ..., "d": ...}`).
    GatewaySend {
        op: u8,
        frame: &'a mut Value,
    },
}

impl<'a> Event<'a> {
    pub fn kind(&self) -> EventKind<'_> {
        match self {
            Self::RestRequest { method, route, .. } => EventKind::RestRequest {
                method: *method,
                route,
            },
            Self::RestResponse { method, route, status, .. } => EventKind::RestResponse {
                method: *method,
                route,
                status: *status,
            },
            Self::GatewayDispatch { event_name, .. } => EventKind::GatewayDispatch { event_name },
            Self::GatewaySend { op, .. } => EventKind::GatewaySend { op: *op },
        }
    }
}

/// Outcome returned by a plugin for one event.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    /// Leave the event unchanged and continue the chain.
    Pass,
    /// Event body/payload was mutated in place; continue the chain.
    Changed,
    /// Drop the event (used for Gateway frames or cancelling a request).
    Drop,
    /// Answer a REST request locally without hitting Discord.
    Reply { status: u16, body: Option<Value> },
}
