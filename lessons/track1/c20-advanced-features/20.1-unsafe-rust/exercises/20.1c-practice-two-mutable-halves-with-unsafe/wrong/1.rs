use std::slice;

pub fn split_at_mut_raw(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    assert!(mid <= len, "mid out of range: {mid} > {len}");
    let ptr = values.as_mut_ptr();
    // SAFETY: mid <= len, so both ranges lie inside the slice, and they don't
    // overlap, so handing out two mutable slices never aliases.
    unsafe { (slice::from_raw_parts_mut(ptr, mid), slice::from_raw_parts_mut(ptr.add(mid.saturating_sub(1)), len - mid)) }
}
