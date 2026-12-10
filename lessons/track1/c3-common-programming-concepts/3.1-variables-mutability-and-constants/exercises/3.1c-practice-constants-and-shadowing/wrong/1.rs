const SECONDS_PER_MINUTE: u32 = 60;
const SECONDS_PER_HOUR: u32 = 3600;

fn to_seconds(hours: u32, minutes: u32, seconds: u32) -> u32 {
    hours * SECONDS_PER_MINUTE + minutes * SECONDS_PER_HOUR + seconds
}

fn trimmed_len(text: &str) -> usize {
    let text = text.trim();
    text.len()
}
