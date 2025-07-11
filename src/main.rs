use crate::cli::Args;
use crate::config::Config;
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, Uri};
use axum::response::Response;
use axum::routing::any;
use clap::Parser;
use owo_colors::OwoColorize;
use reqwest::Client;
use std::fs;
use tokio::net::TcpListener;
use tokio::signal;
use tower_http::trace::TraceLayer;
use tracing::{Level, error, info};

mod cli;
mod config;

#[derive(thiserror::Error, Debug)]
pub enum ApplicationError {
    #[error("Cannot load configuration file: {0}")]
    FileLoadingError(#[from] std::io::Error),
    #[error("Cannot parse configuration file: {0}")]
    ConfigParseError(#[from] toml::de::Error),
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(Level::DEBUG)
        .init();

    let args = Args::parse();

    let cfg_data = fs::read_to_string(&args.config)?;
    let config: Config = toml::from_str(cfg_data.as_str())?;

    let target = format!("{}:{}", config.dst_host, config.dst_port);

    let app: Router = Router::new().layer(TraceLayer::new_for_http()).route(
        "/{*wildcard}",
        any(move |req| proxy_handler(req, target.clone())),
    );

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

async fn proxy_handler(
    mut req: Request<Body>,
    target: String,
) -> Result<Response<Body>, StatusCode> {
    let uri = format!(
        "{}{}",
        target,
        req.uri().path_and_query().map(|x| x.as_str()).unwrap_or("")
    );
    *req.uri_mut() = uri.parse::<Uri>().map_err(|_| StatusCode::BAD_REQUEST)?;

    let client = Client::new();
    let reqwest_request = reqwest::Request::new(
        req.method().clone(),
        uri.parse::<reqwest::Url>()
            .map_err(|_| StatusCode::BAD_REQUEST)?,
    );

    match client.execute(reqwest_request).await {
        Ok(response) => {
            let status = response.status();
            let headers = response.headers().clone();
            let body = response
                .bytes()
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            let mut axum_response = Response::builder().status(status);
            for (key, value) in headers {
                if let Some(key) = key {
                    axum_response = axum_response.header(key, value);
                }
            }

            Ok(axum_response.body(Body::from(body)).unwrap())
        }
        Err(err) => {
            error!("Failed to forward request: {}", err);
            Err(StatusCode::BAD_GATEWAY)
        }
    }
}
