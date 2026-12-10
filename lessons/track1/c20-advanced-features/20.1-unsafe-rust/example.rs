use std::slice;

/// Splits a slice into two mutable halves at `mid`.
fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    let ptr = values.as_mut_ptr();
    assert!(mid <= len);
    // SAFETY: the two ranges [0, mid) and [mid, len) do not overlap
    // and both lie inside the original slice.
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

unsafe extern "C" {
    safe fn abs(input: i32) -> i32;   // a C library function we promise is safe to call
}

fn main() {
    let mut v = vec![1, 2, 3, 4, 5, 6];
    let (a, b) = split_at_mut(&mut v, 3);
    a[0] = 10;
    b[0] = 40;
    println!("{v:?}");

    let x = 5;
    let r = &raw const x;                 // creating a raw pointer is safe
    unsafe { println!("r points to {}", *r); } // dereferencing is not
    println!("abs(-3) according to C: {}", abs(-3));
}