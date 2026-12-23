use std::net::IpAddr;
use std::time::SystemTime;

/// What the gateway knows about an incoming request.
#[derive(Debug, Clone)]
pub struct GatewayRequestContext {
    pub request_id: String,
    pub client_ip: IpAddr,
    pub method: String,
    pub path: String,
}

/// Why a request was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DenyReason {
    InvalidToken,
    Unauthorized,
    IpBlocked,
    RateLimitExceeded,
    PolicyViolation,
}

impl DenyReason {
    pub fn status_code(self) -> u16 {
        match self {
            Self::InvalidToken => 401,
            Self::RateLimitExceeded => 429,
            Self::Unauthorized | Self::IpBlocked | Self::PolicyViolation => 403,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityDecision {
    Allow,
    Deny(DenyReason),
}

#[derive(Debug, Clone)]
pub struct SecurityEvent {
    pub request_id: String,
    pub decision: SecurityDecision,
    pub timestamp: SystemTime,
}

#[derive(Debug, Clone)]
pub struct UpstreamConfig {
    pub url: String,
    pub timeout_ms: u64,
}

#[derive(Debug, Clone)]
pub struct RouteConfig {
    pub path_prefix: String,
    pub methods: Vec<String>,
    pub upstream: UpstreamConfig,
    pub enabled: bool,
}