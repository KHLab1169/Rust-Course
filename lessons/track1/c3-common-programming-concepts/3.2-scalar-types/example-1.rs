fn main() {
    println!("u8: {}..={}, i32: {}..={}", u8::MIN, u8::MAX, i32::MIN, i32::MAX);

    let level: u8 = 250;
    println!("checked:    {:?} and {:?}", level.checked_add(5), level.checked_add(10));
    println!("saturating: {}", level.saturating_add(10));
    println!("wrapping:   {}", level.wrapping_add(10));
    println!("overflowing:{:?}", level.overflowing_add(10));

    println!("-7 / 2 = {}, -7 % 2 = {}, 7.0 / 2.0 = {}", -7 / 2, -7 % 2, 7.0 / 2.0);
    println!("0.1 + 0.2 = {}", 0.1 + 0.2);

    let big: i32 = 300;
    println!("300 as u8 = {} (truncated), try_from: {:?}", big as u8, u8::try_from(big));
    let crab = '🦀';
    println!("{crab} is a char of {} bytes in memory, {} bytes in UTF-8", std::mem::size_of::<char>(), crab.len_utf8());
}