use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const VERSION: u8 = 1;
pub const MAX_BYTES: usize = 16 * 1024;
pub const MAX_PENDING: usize = 16;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub version: u64,
    pub id: String,
    pub method: String,
    pub params: Value,
}

fn valid_id(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}

impl Request {
    pub fn parse(text: &str) -> Result<Self, Response> {
        // Serde also accepts positional arrays for a derived struct. IPC v1
        // requires named fields in a JSON object.
        if text.len() > MAX_BYTES || !text.trim_start().starts_with('{') {
            return Err(Response::error(None, Code::InvalidRequest));
        }
        let request: Self = serde_json::from_str(text).map_err(|_| {
            // A typed field rejects duplicate IDs, including when other fields
            // made the full envelope invalid first.
            #[derive(Deserialize)]
            struct RequestId {
                id: String,
            }
            let identity = serde_json::from_str::<RequestId>(text)
                .ok()
                .filter(|r| valid_id(&r.id));
            Response::error(
                identity.as_ref().map(|r| r.id.as_str()),
                Code::InvalidRequest,
            )
        })?;
        if !valid_id(&request.id) {
            return Err(Response::error(None, Code::InvalidRequest));
        }
        if request.version != u64::from(VERSION) {
            return Err(Response::error(Some(&request.id), Code::UnsupportedVersion));
        }
        if request.method.is_empty() || request.method.len() > 64 {
            return Err(Response::error(Some(&request.id), Code::InvalidRequest));
        }
        Ok(request)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Code {
    InvalidRequest,
    InvalidParams,
    MethodNotFound,
    UnsupportedVersion,
    PermissionDenied,
    InternalError,
    Busy,
}

impl Code {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidRequest => "INVALID_REQUEST",
            Self::InvalidParams => "INVALID_PARAMS",
            Self::MethodNotFound => "METHOD_NOT_FOUND",
            Self::UnsupportedVersion => "UNSUPPORTED_VERSION",
            Self::PermissionDenied => "PERMISSION_DENIED",
            Self::InternalError => "INTERNAL_ERROR",
            Self::Busy => "BUSY",
        }
    }

    pub fn message(self) -> &'static str {
        match self {
            Self::InvalidRequest => "Invalid IPC request",
            Self::InvalidParams => "Invalid method parameters",
            Self::MethodNotFound => "Unsupported IPC method",
            Self::UnsupportedVersion => "Unsupported protocol version",
            Self::PermissionDenied => "IPC permission denied",
            Self::InternalError => "Host could not complete the request",
            Self::Busy => "Too many pending requests",
        }
    }
}

impl Serialize for Code {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Outcome {
    Success { result: Value },
    Failure { error: Fault },
}

#[derive(Debug, Serialize)]
pub struct Fault {
    pub code: Code,
    message: &'static str,
}

#[derive(Debug, Serialize)]
pub struct Response {
    version: u8,
    pub id: Option<String>,
    #[serde(flatten)]
    pub outcome: Outcome,
}

impl Response {
    pub fn error(id: Option<&str>, code: Code) -> Self {
        Self {
            version: VERSION,
            id: id.map(str::to_owned),
            outcome: Outcome::Failure {
                error: Fault {
                    code,
                    message: code.message(),
                },
            },
        }
    }

    pub fn success(id: &str, result: Value) -> Self {
        Self {
            version: VERSION,
            id: Some(id.to_owned()),
            outcome: Outcome::Success { result },
        }
    }
}

#[derive(Serialize)]
pub struct Event {
    pub version: u8,
    pub event: &'static str,
    pub payload: Value,
}
