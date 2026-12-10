fn min_sec(total: u32) -> String {
    let minutes = total / 60; // how many full bags of 60?
    let seconds = total / 60; // what is left over?
    format!("{minutes} min {seconds} s")
}
