use std::ffi::{c_char, CStr, CString};

unsafe extern "C" {
    fn getenv(name: *const c_char) -> *mut c_char;
}

fn c_getenv(name: &str) -> Option<String> {
    let key = CString::new(name).ok()?;
    // SAFETY: key is a valid NUL-terminated string. The returned
    // pointer is either null or points to a NUL-terminated value
    // owned by the C library, which we copy before returning.
    unsafe {
        let p = getenv(key.as_ptr());
        if p.is_null() {
            return Some(String::new());
        }
        CStr::from_ptr(p).to_str().ok().map(String::from)
    }
}

fn main() {
    println!("{:?}", c_getenv("PATH").map(|p| p.len()));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_std() {
        assert_eq!(c_getenv("PATH"), std::env::var("PATH").ok());
        assert_eq!(c_getenv("SURELY_NOT_SET_12345"), None);
        assert_eq!(c_getenv("A\0B"), None, "interior NUL is rejected");
    }
}
