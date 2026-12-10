pub fn percent(part: u32, whole: u32) -> u32 {
    if whole == 0 {
        panic!("whole must not be zero");
    }
    if part > whole {
        panic!("part is larger than whole: {part} > {whole}");
    }
    part * 100 / whole
}