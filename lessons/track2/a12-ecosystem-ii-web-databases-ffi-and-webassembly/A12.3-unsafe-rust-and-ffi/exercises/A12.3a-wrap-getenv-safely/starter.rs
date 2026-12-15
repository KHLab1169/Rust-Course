use std::ffi::{c_char, CStr, CString};

unsafe extern "C" {
    fn getenv(name: *const c_char) -> *mut c_char;
}

fn c_getenv(name: &str) -> Option<String> {
    todo!()
}

fn main() {
    println!("{:?}", c_getenv("PATH").map(|p| p.len()));
}
