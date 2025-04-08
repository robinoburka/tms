use crate::cli::Args;
use crate::config::{Config, Method};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::IntoResponse;
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Router, http};
use clap::Parser;
use owo_colors::OwoColorize;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;
use tokio::signal;
use tower_http::trace::TraceLayer;
use tracing::{Level, error, info};

mod cli;
mod config;

#[derive(thiserror::Error, Debug)]
pub enum ApplicationError {
    #[error("File does not exists: {0}")]
    FileNotExist(PathBuf),
    #[error("Not a readable file: {0}")]
    NotReadable(PathBuf),
    #[error("Cannot load configuration file: {0}")]
    FileLoadingError(#[from] std::io::Error),
    #[error("Cannot parse configuration file: {0}")]
    ConfigParseError(#[from] toml::de::Error),
}

#[derive(thiserror::Error, Debug)]
pub enum HandlerError {
    #[error("Cannot load file: {0}")]
    FileNotLoaded(#[from] std::io::Error),
    #[error("MIME type detection error: {0}")]
    MimeDetection(#[from] header::InvalidHeaderValue),
    #[error("Can't create a response: {0}")]
    Response(#[from] http::Error),
}
impl IntoResponse for HandlerError {
    fn into_response(self) -> Response {
        error!("Handler Error: {}", self);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Internal Server Error: {}", self),
        )
            .into_response()
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(Level::DEBUG)
        .init();

    let args = Args::parse();

    let cfg_data = fs::read_to_string(&args.config)?;
    let config: Config = toml::from_str(cfg_data.as_str())?;

    let mut app: Router = Router::new();
    for route in config.routes.iter() {
        info!(
            "Installing route {} for path: {}",
            format!("{} {}", route.method, route.route)
                .bright_cyan()
                .bold(),
            route.path.display().bright_yellow().bold()
        );
        if !route.path.exists() {
            error!(
                "Path {} does not exists",
                route.path.display().bright_yellow().bold()
            );
            anyhow::bail!(ApplicationError::FileNotExist(route.path.clone()));
        }
        if !route.path.is_file() && !route.path.is_symlink() {
            error!(
                "Path {} doesn't represent a file",
                route.path.display().bright_yellow().bold()
            );
            anyhow::bail!(ApplicationError::NotReadable(route.path.clone()));
        }

        let path = Arc::new(route.path.clone());
        match route.method {
            Method::Get => app = app.route(&route.route, get(move || handler(path.clone()))),
            Method::Post => app = app.route(&route.route, post(move || handler(path.clone()))),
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

async fn handler(path: Arc<PathBuf>) -> Result<Response, HandlerError> {
    let mut file = tokio::fs::File::open(&*path).await?;
    let mut contents = Vec::new();
    file.read_to_end(&mut contents).await?;

    let mime_type = mime_guess::from_path(&*path).first_or_octet_stream();
    let response: Response = Response::builder()
        .status(StatusCode::OK)
        .header(
            header::CONTENT_TYPE,
            HeaderValue::from_str(mime_type.as_ref())?,
        )
        .body(contents.into())?;

    Ok(response)
}
