use std::ffi::{c_char, c_int, c_void, CStr, CString};

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
    fn qsort(base: *mut c_void, n: usize, size: usize, cmp: extern "C" fn(*const c_void, *const c_void) -> c_int);
}

/// Safe wrapper: a CString always ends with a NUL byte.
fn c_len(s: &str) -> usize {
    let c = CString::new(s).expect("no interior NUL bytes");
    // SAFETY: c is a valid, NUL-terminated string that lives for the call.
    unsafe { strlen(c.as_ptr()) }
}

extern "C" fn cmp_i32(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: qsort passes pointers to elements of our i32 slice.
    let (a, b) = unsafe { (*(a as *const i32), *(b as *const i32)) };
    a.cmp(&b) as c_int
}

fn c_sort(v: &mut [i32]) {
    // SAFETY: the pointer, length and element size describe v exactly.
    unsafe { qsort(v.as_mut_ptr().cast(), v.len(), std::mem::size_of::<i32>(), cmp_i32) }
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_add(a: c_int, b: c_int) -> c_int { a + b }   // callable from C

fn main() {
    println!("{}", c_len("héllo"));
    let mut v = [5, -2, 9, 0];
    c_sort(&mut v);
    println!("{v:?}");
    let owned = CString::new("back from C").unwrap();
    let view: &CStr = owned.as_c_str();
    println!("{} {}", view.to_str().unwrap(), rust_add(2, 3));
}