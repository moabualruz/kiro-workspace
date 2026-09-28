// CI linting contract: every target passes strict Clippy.

use std::process::Command;

#[test]
fn all_targets_pass_strict_clippy() {
    let output = Command::new("cargo")
        .args([
            "clippy",
            "--all-targets",
            "--all-features",
            "--locked",
            "--",
            "-D",
            "warnings",
        ])
        .current_dir("automation")
        .output()
        .expect("Failed to run cargo clippy");

    assert!(
        output.status.success(),
        "Strict Clippy failed.\nStderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
