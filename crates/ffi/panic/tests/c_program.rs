//! Builds `c/main.c` against the crate's static library and runs it, the way a C project
//! would use it.

use std::env;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn c_program_survives_a_rust_panic() {
    let library = build_static_library();

    let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let program = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("mean");
    let compiler = env::var("CC").unwrap_or_else(|_| "cc".to_string());
    let status = Command::new(compiler)
        .arg(crate_dir.join("c/main.c"))
        .arg("-I")
        .arg(crate_dir.join("include"))
        .arg(&library)
        // The system libraries the Rust standard library needs, from
        // `cargo rustc --lib --crate-type staticlib -- --print native-static-libs`.
        .args(native_libs())
        .arg("-o")
        .arg(&program)
        .status()
        .unwrap();
    assert!(status.success(), "the C program did not compile");

    let output = Command::new(&program).output().unwrap();
    assert!(
        output.status.success(),
        "the C program got the wrong status codes"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "mean of 3 values: status 0, mean 5\nmean of 0 values: status -2\n"
    );
}

fn native_libs() -> &'static [&'static str] {
    if cfg!(target_os = "macos") {
        &["-lSystem", "-lc", "-lm"]
    } else {
        &[
            "-lgcc_s",
            "-lutil",
            "-lrt",
            "-lpthread",
            "-lm",
            "-ldl",
            "-lc",
        ]
    }
}

/// Builds the crate's `staticlib`, which `cargo test` does not, and returns its path.
fn build_static_library() -> PathBuf {
    let output = Command::new(env!("CARGO"))
        .args(["build", "--quiet", "--lib", "--message-format=json"])
        .args(["--package", env!("CARGO_PKG_NAME")])
        .output()
        .unwrap();
    assert!(output.status.success(), "cargo build failed");
    // Each JSON message lists the files it produced; take the `.a`.
    String::from_utf8(output.stdout)
        .unwrap()
        .split('"')
        .find(|s| s.ends_with("libffi_panic.a"))
        .map(PathBuf::from)
        .expect("cargo did not report a static library")
}
