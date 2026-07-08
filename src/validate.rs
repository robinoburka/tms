use crate::config::{Config, Response};
use std::path::PathBuf;

#[derive(thiserror::Error, Debug)]
pub enum RouteError {
    #[error("{context}: must define `path`, `status`, or both — neither was set")]
    EmptyResponse { context: String },
    #[error("{context}: `status` {status} is not a valid HTTP status code")]
    InvalidStatusCode { context: String, status: u16 },
    #[error("{context}: body_match rule #{index} has an empty `match` table")]
    EmptyMatch { context: String, index: usize },
    #[error(
        "{context}: body_match rules #{first} and #{second} have identical `match` criteria — #{second} is unreachable"
    )]
    DuplicateMatch {
        context: String,
        first: usize,
        second: usize,
    },
    #[error("{context}: file does not exist: {path}", path = path.display())]
    FileNotExist { context: String, path: PathBuf },
    #[error("{context}: not a readable file: {path}", path = path.display())]
    NotReadable { context: String, path: PathBuf },
}

fn is_valid_status(status: u16) -> bool {
    (100..=599).contains(&status)
}

fn check_response_shape(response: &Response, context: &str, errors: &mut Vec<RouteError>) {
    if response.path.is_none() && response.status.is_none() {
        errors.push(RouteError::EmptyResponse {
            context: context.to_string(),
        });
    }
    if let Some(status) = response.status
        && !is_valid_status(status)
    {
        errors.push(RouteError::InvalidStatusCode {
            context: context.to_string(),
            status,
        });
    }
}

fn check_response_file(response: &Response, context: &str, errors: &mut Vec<RouteError>) {
    let Some(path) = &response.path else {
        return;
    };
    if !path.exists() {
        errors.push(RouteError::FileNotExist {
            context: context.to_string(),
            path: path.clone(),
        });
    } else if !path.is_file() && !path.is_symlink() {
        errors.push(RouteError::NotReadable {
            context: context.to_string(),
            path: path.clone(),
        });
    }
}

impl Config {
    /// Structural validation: response shapes, match tables, status codes.
    /// No filesystem access.
    pub fn validate(&self) -> Vec<RouteError> {
        let mut errors = Vec::new();

        for route in &self.routes {
            let label = route.label();
            check_response_shape(&route.response, &label, &mut errors);

            for (index, rule) in route.body_match.iter().enumerate() {
                if rule.matcher.is_empty() {
                    errors.push(RouteError::EmptyMatch {
                        context: label.clone(),
                        index,
                    });
                }
                check_response_shape(
                    &rule.response,
                    &format!("{label} body_match #{index}"),
                    &mut errors,
                );
            }

            for i in 0..route.body_match.len() {
                for j in (i + 1)..route.body_match.len() {
                    if !route.body_match[i].matcher.is_empty()
                        && route.body_match[i].matcher == route.body_match[j].matcher
                    {
                        errors.push(RouteError::DuplicateMatch {
                            context: label.clone(),
                            first: i,
                            second: j,
                        });
                    }
                }
            }
        }

        errors
    }

    /// Filesystem checks: every referenced file exists and is readable.
    /// Meant to run only once `validate()` has come back clean.
    pub fn check_files(&self) -> Vec<RouteError> {
        let mut errors = Vec::new();

        for route in &self.routes {
            let label = route.label();
            check_response_file(&route.response, &label, &mut errors);
            for (index, rule) in route.body_match.iter().enumerate() {
                check_response_file(
                    &rule.response,
                    &format!("{label} body_match #{index}"),
                    &mut errors,
                );
            }
        }

        errors
    }
}
