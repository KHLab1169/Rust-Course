use tracing::{debug, info, instrument, warn};

#[instrument]                          // logs entry with the arguments
fn charge(customer: &str, cents: u64) -> Result<u64, String> {
    debug!("validating amount");
    if cents == 0 {
        warn!(customer, "zero charge rejected");
        return Err("amount must be positive".into());
    }
    info!(cents, "charged");
    Ok(cents)
}

fn main() {
    tracing_subscriber::fmt().with_max_level(tracing::Level::DEBUG).with_target(false).without_time().init();
    let _ = charge("noor", 1999);
    let _ = charge("sam", 0);
}