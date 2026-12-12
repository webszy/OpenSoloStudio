mod diagnostics;
mod protocol;

pub use diagnostics::DiagnosticLog;
pub use protocol::{Code, Event, MAX_BYTES, MAX_PENDING, Outcome, Request, Response, VERSION};
use serde_json::{Value, json};

/// Both native button actions and authenticated web requests run on the UI thread.
pub struct DemoHost {
    counter: u32,
    dark: bool,
    revision: u64,
}

impl DemoHost {
    pub fn new(dark: bool) -> Self {
        Self {
            counter: 0,
            dark,
            revision: 0,
        }
    }

    pub fn counter(&self) -> u32 {
        self.counter
    }

    fn state(&self) -> Value {
        json!({"value": self.counter, "revision": self.revision})
    }

    fn theme(&self) -> Value {
        json!({"mode": if self.dark { "dark" } else { "light" }, "revision": self.revision})
    }

    pub fn set_theme(&mut self, dark: bool) -> Option<Event> {
        if self.dark == dark {
            return None;
        }
        self.dark = dark;
        self.revision += 1;
        Some(Event {
            version: VERSION,
            event: "app.theme.changed",
            payload: self.theme(),
        })
    }

    fn set_counter(&mut self, value: u32) -> Event {
        self.counter = value;
        self.revision += 1;
        Event {
            version: VERSION,
            event: "demo.counter.changed",
            payload: self.state(),
        }
    }

    pub fn increment(&mut self) -> Result<Event, Code> {
        let next = self.counter.checked_add(1).ok_or(Code::InternalError)?;
        Ok(self.set_counter(next))
    }

    pub fn reset(&mut self) -> Event {
        self.set_counter(0)
    }

    pub fn dispatch(&mut self, request: &Request) -> (Response, Option<Event>) {
        let empty = request.params.as_object().is_some_and(|p| p.is_empty());
        let mut event = None;
        let result = match request.method.as_str() {
            "demo.echo" => request
                .params
                .as_object()
                .filter(|p| p.len() == 1)
                .and_then(|p| p.get("message")?.as_str())
                .filter(|s| s.len() <= 2048)
                .map(|message| json!({"message":message}))
                .ok_or(Code::InvalidParams),
            "demo.getState" if empty => Ok(self.state()),
            "demo.increment" if empty => self.increment().map(|change| {
                let state = change.payload.clone();
                event = Some(change);
                state
            }),
            "app.getInfo" if empty => Ok(json!({
                "name": crate::PRODUCT_NAME, "version": env!("CARGO_PKG_VERSION"), "protocolVersion": VERSION
            })),
            "app.getTheme" if empty => Ok(self.theme()),
            "demo.getState" | "demo.increment" | "app.getInfo" | "app.getTheme" => {
                Err(Code::InvalidParams)
            }
            _ => Err(Code::MethodNotFound),
        };
        let response = match result {
            Ok(value) => Response::success(&request.id, value),
            Err(code) => Response::error(Some(&request.id), code),
        };
        (response, event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(method: &str, params: Value) -> Request {
        Request::parse(&json!({"version":1,"id":"r-1","method":method,"params":params}).to_string())
            .unwrap()
    }

    #[test]
    fn envelopes_and_limits() {
        let body = json!({"version":1,"id":"r-1","method":"demo.getState","params":{}});
        assert_eq!(
            serde_json::to_value(Request::parse(&body.to_string()).unwrap()).unwrap(),
            body
        );
        for (input, code, id) in [
            ("{".into(), "INVALID_REQUEST", Value::Null),
            (
                json!({"id":"valid","version":"1"}).to_string(),
                "INVALID_REQUEST",
                json!("valid"),
            ),
            (
                body.to_string().replace("\"r-1\"", "\"bad id\""),
                "INVALID_REQUEST",
                Value::Null,
            ),
            (
                body.to_string().replace("\"version\":1", "\"version\":2"),
                "UNSUPPORTED_VERSION",
                json!("r-1"),
            ),
            ("x".repeat(MAX_BYTES + 1), "INVALID_REQUEST", Value::Null),
        ] {
            let error = serde_json::to_value(Request::parse(&input).unwrap_err()).unwrap();
            assert_eq!(
                (error["error"]["code"].as_str(), &error["id"]),
                (Some(code), &id)
            );
            assert!(error.get("result").is_none());
        }
    }

    #[test]
    fn request_requires_an_object_and_an_unambiguous_id() {
        for (text, id) in [
            (r#"[1,"r-1","demo.getState",{}]"#, None),
            (
                r#"{"id":"first","id":"last","version":1,"method":"demo.getState","params":{}}"#,
                None,
            ),
            (
                r#"{"id":"r\u002d1","version":1,"method":"demo.getState","extra":true}"#,
                Some("r-1"),
            ),
        ] {
            let response = Request::parse(text).unwrap_err();
            assert_eq!(response.id.as_deref(), id);
            assert!(
                matches!(response.outcome, Outcome::Failure { error } if error.code == Code::InvalidRequest)
            );
        }
    }

    #[test]
    fn echo_preserves_unicode_and_control_characters() {
        let mut host = DemoHost::new(false);
        let message = "引号\" \\\n🙂\u{2028}</script>";
        let req = request("demo.echo", json!({"message":message}));
        let (res, event) = host.dispatch(&req);
        let value = serde_json::to_value(res).unwrap();
        assert_eq!(
            value,
            json!({"version":1,"id":"r-1","result":{"message":message}})
        );
        assert!(event.is_none());
    }

    #[test]
    fn invalid_calls_never_change_state() {
        let mut host = DemoHost::new(false);
        for (req, expected) in [
            (request("other", json!({})), Code::MethodNotFound),
            (
                request("demo.increment", json!({"value":5})),
                Code::InvalidParams,
            ),
            (request("app.getTheme", Value::Null), Code::InvalidParams),
            (
                request("demo.echo", json!({"message":"a".repeat(2049)})),
                Code::InvalidParams,
            ),
        ] {
            let (res, event) = host.dispatch(&req);
            assert!(matches!(res.outcome, Outcome::Failure { error } if error.code == expected));
            assert!(event.is_none());
        }
        assert_eq!(host.counter, 0);
        host.counter = u32::MAX;
        let (res, event) = host.dispatch(&request("demo.increment", json!({})));
        assert!(
            matches!(res.outcome, Outcome::Failure { error } if error.code == Code::InternalError)
        );
        assert!(event.is_none());
        assert_eq!(host.counter, u32::MAX);
    }

    #[test]
    fn native_and_web_share_one_state() {
        let mut host = DemoHost::new(false);
        let first = host.increment().unwrap();
        let (_, second) = host.dispatch(&request("demo.increment", json!({})));
        assert_eq!(first.payload["value"], 1);
        assert_eq!(second.unwrap().payload, json!({"value":2,"revision":2}));
        assert_eq!(host.reset().payload["value"], 0);
        assert_eq!(host.set_theme(true).unwrap().payload["mode"], "dark");
        assert!(host.set_theme(true).is_none());
    }
}
