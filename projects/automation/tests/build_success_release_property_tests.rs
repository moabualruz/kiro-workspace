//! Property 13: the workspace builds successfully in release mode.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn release_build_produces_a_reasonable_executable() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("cargo")
        .args(["build", "--release", "--all-features", "--locked"])
        .current_dir(&manifest_dir)
        .output()
        .expect("Failed to execute cargo build --release");

    assert!(
        output.status.success(),
        "cargo build --release failed with exit code: {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );

    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| manifest_dir.join("target"));
    let binary_path =
        target_dir
            .join("release")
            .join(if cfg!(windows) { "wst.exe" } else { "wst" });
    let metadata = fs::metadata(&binary_path).unwrap_or_else(|error| {
        panic!(
            "Release binary missing at {}: {error}",
            binary_path.display()
        )
    });

    assert!(
        (1_048_576..52_428_800).contains(&metadata.len()),
        "Release binary size is unreasonable: {} bytes",
        metadata.len()
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        assert_ne!(
            metadata.permissions().mode() & 0o111,
            0,
            "Release binary is not executable"
        );
    }
}
