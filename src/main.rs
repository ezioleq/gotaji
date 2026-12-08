mod auth;
mod config;
mod tasks;

use anyhow::Ok;

use crate::config::Config;

fn main() -> anyhow::Result<()> {
    // auth, status, run, dry-run

    let config = Config::load("config.toml")?;

    auth::authorize(&config.google)?;

    Ok(())
}
