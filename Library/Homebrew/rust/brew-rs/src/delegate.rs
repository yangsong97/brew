use crate::BrewResult;
use crate::homebrew;
use anyhow::Context;
use std::process::{Command, Stdio};

pub(crate) fn run(args: &[String]) -> BrewResult<u8> {
    run_command(args)
}

pub(crate) fn run_with_warning(args: &[String], command_name: &str) -> BrewResult<u8> {
    eprintln!("Warning: brew-rs is handing {command_name} back to the Ruby backend.");
    run_command(args)
}

fn run_command(args: &[String]) -> BrewResult<u8> {
    let status = Command::new(homebrew::brew_file()?)
        .args(args)
        .env_remove("HOMEBREW_RUST_FRONTEND")
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .context("Failed to delegate to brew")?;

    Ok(status.code().unwrap_or(1).clamp(0, 255) as u8)
}
