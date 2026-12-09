mod auth;
mod config;
mod tasks;

use anyhow::Ok;

use crate::config::Config;

fn main() -> anyhow::Result<()> {
    // auth, status, run, dry-run

    let config = Config::load("config.toml")?;

    auth::authorize(&config.google)?;

    let access_token = auth::get_access_token()?;

    let client = tasks::TasksClient::new(access_token);
    let list = client.list_tasklists(10, None)?;

    let tasklist = list.items.get(0).unwrap();
    let list = client.list_tasks(tasklist.id.to_owned(), 10, None, false);

    println!("{:?}", list);

    Ok(())
}
