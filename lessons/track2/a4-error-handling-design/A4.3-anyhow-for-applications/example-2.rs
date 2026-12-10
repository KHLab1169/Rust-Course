use anyhow::{Context, Result};

fn read_port() -> Result<u16> {
    let raw = std::env::var("APP_PORT").context("APP_PORT is not set")?;
    raw.parse().with_context(|| format!("APP_PORT={raw:?} is not a valid port"))
}

fn main() -> Result<()> {
    let port = read_port().context("could not start the server")?;
    println!("listening on {port}");
    Ok(())
}