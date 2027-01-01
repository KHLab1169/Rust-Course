fn version_banner(major: u32, minor: u32, patch: u32) -> String {
    format!("Rust {major}.{patch}.{minor}")
}
