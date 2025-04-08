use serde::Deserialize;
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

#[derive(Deserialize, Debug)]
pub struct Route {
    #[serde(default)]
    pub method: Method,
    pub route: String,
    pub path: PathBuf,
}

#[derive(Deserialize, Debug)]
pub struct Config {
    pub routes: Vec<Route>,
}
