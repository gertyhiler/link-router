mod config;

#[cfg(target_os = "macos")]
mod config_editor;
#[cfg(target_os = "macos")]
mod macos;

use config::{Config, Result};
use std::{env, path::PathBuf, process::ExitCode};

fn user_config_path() -> Option<PathBuf> {
    env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| home.join("Library/Application Support/Link Router/config.toml"))
}

fn config_path() -> Result<PathBuf> {
    if let Some(user_config) = user_config_path()
        && user_config.try_exists()?
    {
        return Ok(user_config);
    }

    let executable = env::current_exe()?;
    if let Some(contents) = executable.parent().and_then(|path| path.parent())
        && contents.ends_with("Contents")
    {
        return Ok(contents.join("Resources/config.toml"));
    }
    Ok(PathBuf::from("config.toml"))
}

fn run() -> Result<()> {
    let mut args = env::args_os().skip(1).peekable();
    if args.peek().is_none() {
        #[cfg(target_os = "macos")]
        if env::current_exe()?
            .parent()
            .is_some_and(|path| path.ends_with("Contents/MacOS"))
        {
            return macos::run();
        }
        print_help();
        return Ok(());
    }

    let explicit_config = if args.peek().is_some_and(|arg| arg == "--config") {
        args.next();
        Some(PathBuf::from(
            args.next().ok_or("missing path after --config")?,
        ))
    } else {
        None
    };

    let action = args.next();
    let argument = args.next();
    if args.next().is_some() {
        return Err("too many arguments (see --help)".into());
    }
    match (action.as_deref().and_then(|arg| arg.to_str()), argument) {
        (Some("--help" | "-h"), None) => print_help(),
        (Some("check"), Some(url)) => {
            let path = explicit_config.map_or_else(config_path, Ok)?;
            let config = Config::load(&path)?;
            let route = config.route(url.to_str().ok_or("URL must be valid UTF-8")?)?;
            println!("Browser: {}", route.bundle_id);
            println!("Profile directory: {}", route.profile_directory);
            match route.rule_number {
                Some(number) => println!("Rule: {number}"),
                None => println!("Rule: default"),
            }
        }
        _ => return Err("expected check <URL> (see --help)".into()),
    }
    Ok(())
}

fn print_help() {
    println!("Usage: link-router [--config PATH] check <URL>");
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Link Router: {error}");
            ExitCode::FAILURE
        }
    }
}
