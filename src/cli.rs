use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(about = "TMS - Tiny Mock Server")]
pub struct Args {
    #[arg(
        short = 'c',
        long = "config",
        value_name = "PATH",
        help = "Path to configuration file"
    )]
    pub config: PathBuf,
    #[arg(
        short = 'H',
        long = "host",
        value_name = "HOSTNAME",
        help = "Host to bind to",
        default_value = "127.0.0.1"
    )]
    pub host: String,
    #[arg(
        short = 'p',
        long = "port",
        value_name = "INT",
        help = "Port to bind to",
        default_value = "3000"
    )]
    pub port: u16,
}
