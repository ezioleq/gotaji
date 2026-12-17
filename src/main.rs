mod auth;
mod config;
mod tasks;

use std::path::PathBuf;

use crate::{
    auth::CredentialsManager,
    config::Config,
    tasks::{Task, TaskList, TasksClient},
};

use anyhow::Ok;
use clap::{Parser, Subcommand};
use log::debug;
use unicode_segmentation::UnicodeSegmentation;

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

    // TODO: Write default config file if not set and doesn't exist
    let config = Config::load(config_path)?;

    let cred_man = CredentialsManager::new(config.google, credentials_path);

    match args.command {
        Commands::Auth => cred_man.authorize()?,
        Commands::Status => _ = cred_man.is_token_valid()?,
        Commands::Run { dry_run } => do_work(dry_run, &cred_man)?,
    }

    // ---

    // auth::authorize(&config.google)?;

    // let access_token = auth::get_access_token()?;

    // let client = tasks::TasksClient::new(access_token);
    // let tasklists = client.list_tasklists(10, None)?;

    Ok(())
}

// a very dumb name for a method, but I've seen *serious* codebases with such flowers
// gotta change it in the future
fn do_work(dry_run: bool, cred_man: &CredentialsManager) -> anyhow::Result<()> {
    debug!("Is dry run?: {}", dry_run);

    let access_token = cred_man.get_access_token()?;
    let tasks_client = TasksClient::new(access_token);

    // Get task lists

    let mut task_lists: Vec<TaskList> = vec![];
    let mut page_token: Option<String> = None;

    loop {
        let mut list = tasks_client.list_tasklists(10, page_token.as_ref().map(|v| v.as_str()))?; // what is going on
        page_token = list.next_page_token;

        task_lists.append(&mut list.items);

        if page_token.is_none() {
            break;
        }
    }

    // Get tasks

    let mut tasks: Vec<Task> = vec![];

    for list in &task_lists {
        let mut page_token: Option<String> = None;
        loop {
            let mut tasks_page = tasks_client.list_tasks(
                list.id.to_string(),
                20,
                page_token.as_ref().map(|v| v.as_str()),
                false,
            )?;
            page_token = tasks_page.next_page_token;

            tasks.append(&mut tasks_page.items);

            if page_token.is_none() {
                break;
            }
        }
    }

    for task in &tasks {
        if is_prefixed(&task.title) {
            continue;
        }

        println!("- {} - {}", task.id.to_string(), task.title.to_string());
    }

    Ok(())
}

fn is_prefixed(s: &str) -> bool {
    s.graphemes(true).next().and_then(emojis::get).is_some()
}
