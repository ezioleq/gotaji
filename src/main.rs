mod auth;
mod config;
mod tasks;

use std::path::PathBuf;

use crate::config::Config;

use anyhow::Ok;
use clap::{Parser, Subcommand};
use log::debug;

#[derive(Debug, Parser)]
#[command(version)]
struct Args {
    /// Commands
    #[command(subcommand)]
    command: Commands,

    /// Override configuration path
    #[arg(short, long)]
    config_path: Option<PathBuf>,

    /// Override credentials path
    #[arg(short = 'C', long)]
    credentials_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    /// Authorize application via OAuth2
    Auth,
    /// Check application's health
    Status,
    /// Perform task title updates
    Run {
        /// Do not perform any changes (read-only)
        #[arg(long)]
        dry_run: bool,
    },
}

fn main() -> anyhow::Result<()> {
    env_logger::init();
    let args = Args::parse();

    let config_path = match args.config_path {
        Some(path) => path,
        None => config::get_config_path()?,
    };

    let credentials_path = match args.credentials_path {
        Some(path) => path,
        None => config::get_credentials_path()?,
    };

    debug!("Config path: {}", config_path.display());
    debug!("Credentials path: {}", credentials_path.display());

    // TOOD: Write default config file if not set and doesn't exist
    let config = Config::load(config_path)?;

    match args.command {
        Commands::Auth => auth::authorize(&config.google)?,
        Commands::Status => {}
        Commands::Run { dry_run } => {
            debug!("Running dry: {}", dry_run);
        }
    }

    // ---

    // auth::authorize(&config.google)?;

    // let access_token = auth::get_access_token()?;

    // let client = tasks::TasksClient::new(access_token);
    // let tasklists = client.list_tasklists(10, None)?;

    Ok(())
}
