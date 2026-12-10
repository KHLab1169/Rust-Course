$ cargo tree | head
guess v0.1.0
└── rand v0.8.5
    ├── libc v0.2.x
    ├── rand_chacha v0.3.1
    │   ├── ppv-lite86 v0.2.x
    │   └── rand_core v0.6.4
    └── rand_core v0.6.4
$ cargo tree -d
(nothing printed: no duplicate versions)
$ cargo audit
Scanning Cargo.lock for vulnerabilities (12 crate dependencies)
(no advisories found)