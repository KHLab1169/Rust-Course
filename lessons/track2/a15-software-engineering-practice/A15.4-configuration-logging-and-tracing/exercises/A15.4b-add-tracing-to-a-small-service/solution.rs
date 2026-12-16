use std::sync::Mutex;
use tracing::{debug, info, instrument, warn};
use tracing_subscriber::EnvFilter;

#[derive(Default)]
struct Db {
    shifts: Mutex<Vec<(u32, u8)>>,
}

#[instrument(skip(db))]
fn insert(db: &Db, user_id: u32, hours: u8) {
    let mut shifts = db.shifts.lock().unwrap();
    shifts.push((user_id, hours));
    debug!(rows = shifts.len(), "row written");
}

#[instrument(skip(db))]
fn save_shift(db: &Db, user_id: u32, hours: u8) -> Result<(), String> {
    if !(1..=24).contains(&hours) {
        warn!("shift refused");
        return Err(format!("hours must be 1 to 24, got {hours}"));
    }
    insert(db, user_id, hours);
    info!(user_id, "shift saved");
    Ok(())
}

fn main() {
    // RUST_LOG sets the level; without it, only errors are shown.
    tracing_subscriber::fmt().with_env_filter(EnvFilter::from_default_env()).init();
    let db = Db::default();
    for (user_id, hours) in [(7, 8), (9, 6), (7, 30)] {
        if let Err(problem) = save_shift(&db, user_id, hours) {
            println!("not saved: {problem}");
        }
    }
}

// RUST_LOG=info cargo run (times removed):
//  INFO save_shift{user_id=7 hours=8}: shifts: shift saved user_id=7
//  INFO save_shift{user_id=9 hours=6}: shifts: shift saved user_id=9
//  WARN save_shift{user_id=7 hours=30}: shifts: shift refused
//
// RUST_LOG=debug cargo run, the first three lines:
// DEBUG save_shift{user_id=7 hours=8}:insert{user_id=7 hours=8}: shifts: row written rows=1
//  INFO save_shift{user_id=7 hours=8}: shifts: shift saved user_id=7
// DEBUG save_shift{user_id=9 hours=6}:insert{user_id=9 hours=6}: shifts: row written rows=2
//
// I would remove user_id from the "shift saved" event: the span already shows it, so every line
// says it twice. In a real service I would also never log names or a whole request body, because
// they can contain personal data; ids and counts are enough.
