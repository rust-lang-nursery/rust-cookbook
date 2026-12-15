use std::{error::Error, process::Command};

pub fn install_tools() -> Result<(), Box<dyn Error>> {
    // If the list of installed tools changes, update `CONTRIBUTING.md`
    install_mdbook()?;
    install_lychee()?;
    install_aspell()?;
    install_dprint()?;

    Ok(())
}

fn install_mdbook() -> Result<(), Box<dyn Error>> {
    let status = Command::new("cargo")
        .args([
            "install",
            "--version",
            include_str!("../../.mdbook-version"),
            "--locked",
            "mdbook",
        ])
        .status()?;

    if !status.success() {
        return Err("failed to run mdbook install".into());
    }
    Ok(())
}

fn install_dprint() -> Result<(), Box<dyn Error>> {
    let status_dprint = Command::new("cargo")
        .args(["install", "--locked", "dprint"])
        .status()?;

    if !status_dprint.success() {
        return Err("failed to run dprint install".into());
    }

    let status_plugins = Command::new("dprint").args(["install"]).status()?;

    if !status_plugins.success() {
        return Err("failed to install dprint plugins".into());
    }

    Ok(())
}

fn install_lychee() -> Result<(), Box<dyn Error>> {
    let status = Command::new("cargo")
        .args([
            "install",
            "--version",
            include_str!("../../.lychee-version"),
            "--locked",
            "lychee",
        ])
        .status()?;

    if !status.success() {
        return Err("failed to run lychee install".into());
    }
    Ok(())
}

fn install_aspell() -> Result<(), Box<dyn Error>> {
    let status = if cfg!(target_os = "macos") {
        Command::new("brew").args(["install", "aspell"]).status()?
    } else if cfg!(target_os = "linux") {
        Command::new("sudo")
            .args(["apt-get", "install", "aspell", "aspell-en"])
            .status()?
    } else if cfg!(target_os = "windows") {
        // TODO: needs testing
        Command::new("scoop").args(["install", "aspell"]).status()?
    } else {
        return Err("OS not supported".into());
    };

    if !status.success() {
        return Err("failed to run aspell install".into());
    }
    Ok(())
}
