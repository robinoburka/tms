use crate::cli::Args;
use crate::config::{Config, Method};
use crate::handler::handler;
use axum::Router;
use axum::body::Bytes;
use axum::routing::{get, post};
use clap::Parser;
use owo_colors::OwoColorize;
use std::fs;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::signal;
use tower_http::trace::TraceLayer;
use tracing::{Level, error, info};

mod cli;
mod config;
mod handler;
mod validate;

#[derive(thiserror::Error, Debug)]
pub enum ApplicationError {
    #[error("Cannot load configuration file: {0}")]
    FileLoadingError(#[from] std::io::Error),
    #[error("Cannot parse configuration file: {0}")]
    ConfigParseError(#[from] toml::de::Error),
    #[error("Configuration is invalid ({0} error(s) found, see above)")]
    InvalidConfig(usize),
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(Level::DEBUG)
        .init();

    let args = Args::parse();

    let cfg_data = fs::read_to_string(&args.config)?;
    let config: Config = toml::from_str(cfg_data.as_str())?;

    let mut errors = config.validate();
    errors.extend(config.check_files());
    if !errors.is_empty() {
        for err in &errors {
            error!("{}", err.to_string().bright_red().bold());
        }
        anyhow::bail!(ApplicationError::InvalidConfig(errors.len()));
    }

    let mut app: Router = Router::new();
    for route in config.routes {
        info!("Installing route {}", route.label().bright_cyan().bold());

        let route = Arc::new(route);
        let path = route.route.clone();
        match route.method {
            Method::Get => {
                app = app.route(&path, get(move |body: Bytes| handler(route.clone(), body)))
            }
            Method::Post => {
                app = app.route(&path, post(move |body: Bytes| handler(route.clone(), body)))
            }
        }
    }

    app = app.layer(TraceLayer::new_for_http());

    let bind = format!("{}:{}", args.host, args.port);
    info!("Starting server on {}", bind.bright_magenta().bold());
    let listener = TcpListener::bind(bind).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
