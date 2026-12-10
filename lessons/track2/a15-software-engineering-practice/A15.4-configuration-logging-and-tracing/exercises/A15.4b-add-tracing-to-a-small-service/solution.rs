use tracing::{info, instrument};
use tracing_subscriber::EnvFilter;

#[instrument(skip(db))]
async fn save_shift(db: &Db, user_id: u32, hours: u8) -> Result<(), Error> {
    db.insert(user_id, hours).await?;
    info!(user_id, hours, "shift saved");
    Ok(())
}

fn main() {
    tracing_subscriber::fmt().with_env_filter(EnvFilter::from_default_env()).init();
}

RUST_LOG=info: one line per saved shift, with user_id and hours. RUST_LOG=debug adds the debug events (and span enter and exit lines too, once the subscriber is built with .with_span_events(FmtSpan::ENTER | FmtSpan::CLOSE)) and the SQL from the database crate. I would remove the event that logged the whole request body: it is noisy and can contain personal data; ids and counts are enough.