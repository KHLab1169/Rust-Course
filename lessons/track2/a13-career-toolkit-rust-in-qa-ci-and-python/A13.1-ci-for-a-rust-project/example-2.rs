use std::process::Command;

/// The commands CI runs, in order. Running them locally before pushing avoids a red build.
const GATE: &[(&str, &[&str])] = &[
    ("format", &["fmt", "--all", "--check"]),
    ("lint", &["clippy", "--all-targets", "--", "-D", "warnings"]),
    ("test", &["test", "--quiet"]),
];

fn main() {
    for (name, args) in GATE {
        let shown = format!("cargo {}", args.join(" "));
        // In a real hook: let ok = Command::new("cargo").args(*args).status()?.success();
        let _command = Command::new("cargo").args(*args);
        println!("{name:<7} {shown}");
    }
    println!("{} steps, stop at the first failure", GATE.len());
}