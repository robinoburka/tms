use serde::Deserialize;
use std::collections::HashMap;
use std::fmt::Display;
use std::path::PathBuf;

#[derive(Deserialize, Debug, Default)]
pub enum Method {
    #[serde(rename = "GET")]
    #[default]
    Get,
    #[serde(rename = "POST")]
    Post,
}
impl Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Method::Get => write!(f, "GET"),
            Method::Post => write!(f, "POST"),
        }
    }
}

/// A scalar value to compare a JSON body field against. Nested objects/arrays
/// are rejected at parse time by not being representable here.
#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(untagged)]
pub enum MatchValue {
    String(String),
    Integer(i64),
    Float(f64),
    Bool(bool),
}

impl MatchValue {
    pub fn matches(&self, value: &serde_json::Value) -> bool {
        match self {
            MatchValue::String(s) => value.as_str() == Some(s.as_str()),
            MatchValue::Integer(i) => value.as_i64() == Some(*i),
            MatchValue::Float(f) => value.as_f64() == Some(*f),
            MatchValue::Bool(b) => value.as_bool() == Some(*b),
        }
    }
}

/// What to send back: a file body, a status code, or both. At least one of
/// the two must be set — enforced by `Config::validate`, not by the type,
/// so a bad config still gets a well-formatted error instead of a parse failure.
#[derive(Deserialize, Debug, Default)]
pub struct Response {
    pub path: Option<PathBuf>,
    pub status: Option<u16>,
}

impl Response {
    /// Only ever falls back to 200, and only in the branch where `path` is
    /// `Some` — `validate` guarantees `status` is set whenever `path` is `None`.
    pub fn resolved_status(&self) -> u16 {
        self.status.unwrap_or(200)
    }
}

#[derive(Deserialize, Debug)]
pub struct BodyMatchRule {
    #[serde(rename = "match")]
    pub matcher: HashMap<String, MatchValue>,
    #[serde(flatten)]
    pub response: Response,
}

#[derive(Deserialize, Debug)]
pub struct Route {
    #[serde(default)]
    pub method: Method,
    pub route: String,
    /// Sole response when `body_match` is empty; fallback response when it
    /// isn't and no rule matches.
    #[serde(flatten)]
    pub response: Response,
    #[serde(default)]
    pub body_match: Vec<BodyMatchRule>,
}

impl Route {
    pub fn label(&self) -> String {
        format!("{} {}", self.method, self.route)
    }
}

#[derive(Deserialize, Debug)]
pub struct Config {
    pub routes: Vec<Route>,
}
