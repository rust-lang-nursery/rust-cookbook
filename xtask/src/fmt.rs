use std::{error::Error, process::Command};

use crate::project_root;

pub fn run_fmt(check: bool) -> Result<(), Box<dyn Error>> {
    let args = if check {
        ["fmt", "--all", "--", "--check"].as_slice()
    } else {
        ["fmt", "--all"].as_slice()
    };
    let status = Command::new("cargo")
        .current_dir(project_root())
        .args(args)
        .status()?;

    if !status.success() {
        return Err("failed to run cargo fmt!".into());
    }

    Ok(())
}
