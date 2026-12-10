use std::slice;

fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    assert!(mid <= len, "mid {mid} out of bounds for length {len}");
    let ptr = values.as_mut_ptr();
    // SAFETY: mid <= len was checked, so both ranges are inside the slice,
    // and they do not overlap, so the two &mut never alias.
    unsafe { (slice::from_raw_parts_mut(ptr, mid), slice::from_raw_parts_mut(ptr.add(mid), len - mid)) }
}

static mut CALLS: u32 = 0;

fn count_call() -> u32 {
    // SAFETY: this program is single-threaded, so nothing else accesses CALLS concurrently.
    unsafe {
        CALLS += 1;
        CALLS
    }
}

fn main() {
    let mut data = [1, 2, 3, 4, 5, 6];
    let (left, right) = split_at_mut(&mut data, 2);
    left[0] *= 100;
    right[0] *= 10;
    println!("{data:?}");

    let x = 42;
    let p = &x as *const i32;                 // creating a raw pointer is safe
    // SAFETY: p points to x, which is alive and valid for reads.
    println!("through a raw pointer: {}", unsafe { *p });
    count_call();
    println!("calls: {}", count_call());
}