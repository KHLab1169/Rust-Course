fn month_index(m: &str) -> Option<u32> {
    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"].iter().position(|x| *x == m).map(|i| i as u32)
}

/// Seconds since an arbitrary epoch, good enough for comparing nearby events.
fn parse_ts(line: &str, year: i64) -> Option<i64> {
    let mut parts = line.split_whitespace();
    let month = month_index(parts.next()?)? as i64;
    let day: i64 = parts.next()?.parse().ok()?;
    let hms: Vec<i64> = parts.next()?.split(':').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let [h, m, s] = hms[..] else { return None };
    const DAYS: [i64; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let doy = DAYS[month as usize] + day - 1 + if leap && month > 1 { 1 } else { 0 };
    let days_before_year = (year - 1970) * 365 + (year - 1969) / 4 - (year - 1901) / 100 + (year - 1601) / 400;
    Some(((days_before_year + doy) * 86_400) + h * 3600 + m * 60 + s)
}

/// Lines are in order; a jump backwards of months means the year changed.
fn with_rollover(lines: &[&str], start_year: i64) -> Vec<i64> {
    let mut year = start_year;
    let mut last: Option<i64> = None;
    lines.iter().filter_map(|l| {
        let mut t = parse_ts(l, year)?;
        if last.is_some_and(|prev| t < prev - 30 * 86_400) {
            year += 1;
            t = parse_ts(l, year)?;
        }
        last = Some(t);
        Some(t)
    }).collect()
}

fn main() {
    let lines = [
        "Dec 31 23:59:58 web sshd[901]: Failed password for root from 203.0.113.9 port 4000 ssh2",
        "Dec 31 23:59:59 web sshd[902]: Failed password for root from 203.0.113.9 port 4001 ssh2",
        "Jan  1 00:00:01 web sshd[903]: Failed password for root from 203.0.113.9 port 4002 ssh2",
    ];
    let ts = with_rollover(&lines, 2026);
    println!("gaps between events: {:?} seconds", ts.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>());
    let naive: Vec<i64> = lines.iter().filter_map(|l| parse_ts(l, 2026)).collect();
    println!("without rollover handling the last gap is {} seconds", naive[2] - naive[1]);
    println!("garbage line parses to {:?}", parse_ts("not a log line", 2026));
}