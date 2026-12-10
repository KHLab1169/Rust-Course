use std::ffi::{c_char, c_int, c_void, CStr, CString};

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
    fn qsort(base: *mut c_void, n: usize, size: usize, cmp: extern "C" fn(*const c_void, *const c_void) -> c_int);
    fn getenv(name: *const c_char) -> *const c_char;
}

/// Safe wrapper: the CString guarantees a valid, NUL-terminated pointer.
fn c_len(text: &str) -> Result<usize, std::ffi::NulError> {
    let c = CString::new(text)?;
    // SAFETY: `c` is a valid NUL-terminated string that lives until the end of this function.
    Ok(unsafe { strlen(c.as_ptr()) })
}

extern "C" fn compare_i32(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: qsort only passes pointers to elements of the i32 slice given below.
    let (a, b) = unsafe { (*(a as *const i32), *(b as *const i32)) };
    a.cmp(&b) as c_int
}

fn c_sort(values: &mut [i32]) {
    // SAFETY: pointer, length and element size describe exactly this slice; the comparator matches i32.
    unsafe { qsort(values.as_mut_ptr().cast(), values.len(), size_of::<i32>(), compare_i32) }
}

fn env_var(name: &str) -> Option<String> {
    let key = CString::new(name).ok()?;
    // SAFETY: getenv returns NULL or a pointer to a NUL-terminated string owned by the C runtime.
    let p = unsafe { getenv(key.as_ptr()) };
    if p.is_null() { None } else { Some(unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()) }
}

fn main() {
    println!("strlen(\"ferris\") = {:?}", c_len("ferris"));
    println!("strlen with an inner NUL: {:?}", c_len("bad\0text").map_err(|e| e.to_string()));
    let mut v = [42, -7, 19, 0, 3];
    c_sort(&mut v);
    println!("qsort: {v:?}");
    println!("getenv(\"DEFINITELY_UNSET_VAR\") = {:?}", env_var("DEFINITELY_UNSET_VAR"));
}