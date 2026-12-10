use std::ffi::{c_char, CString};

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
}

fn main() {
    let c = CString::new("hello").unwrap();
    let n = strlen(c.as_ptr());
    println!("{n}");
}