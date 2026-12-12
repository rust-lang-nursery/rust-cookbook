use std::{error::Error, process::Command};

use crate::project_root;

pub fn run_clippy(check: bool) -> Result<(), Box<dyn Error>> {
    let args = if check {
        ["clippy", "--workspace", "--all-targets"].as_slice()
    } else {
        [
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ]
        .as_slice()
    };
    let status = Command::new("cargo")
        .current_dir(project_root())
        .args(args)
        .status()?;

    if !status.success() {
        return Err("failed to run cargo clippy!".into());
    }

    Ok(())
}
