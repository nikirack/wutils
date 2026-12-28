use clap::{Command, CommandFactory, Parser};
use std::env;
use std::ffi::OsString;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "which", about = "Locate a command in PATH")]
struct Args {
    /// Show all matches
    #[arg(short, long)]
    all: bool,

    /// The command to locate
    command: String,
}

/// The clap definition for this tool, used to build the `wutils` help output.
pub fn command() -> Command {
    Args::command()
}

/// Run the tool. `args` is the full argument list, including the program name.
pub fn run(args: Vec<OsString>) -> ExitCode {
    if args.len() == 1 && io::stdin().is_terminal() {
        Args::command().print_help().unwrap();
        return ExitCode::SUCCESS;
    }

    let args = Args::parse_from(args);

    if args.all {
        let list = find_all_commands(&args.command);

        if list.is_empty() {
            eprintln!("not found");
            return ExitCode::FAILURE;
        }

        for prog in list {
            println!("{}", prog.display());
        }

        ExitCode::SUCCESS
    } else {
        match find_command(&args.command) {
            Some(prog) => {
                println!("{}", prog.display());
                ExitCode::SUCCESS
            }
            None => {
                eprintln!("not found");
                ExitCode::FAILURE
            }
        }
    }
}

fn test_path(path: &Path) -> Option<PathBuf> {
    if path.extension().is_some() {
        if path.exists() {
            return Some(path.to_path_buf());
        }
    } else {
        let pathext = env::var("PATHEXT").expect("PATHEXT missing");
        let extentions = pathext.split(";");
        for extention in extentions {
            let candidate = path.with_extension(extention.trim_start_matches(".").to_lowercase());
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    None
}

fn find_command(program: &str) -> Option<std::path::PathBuf> {
    let path = env::var("PATH").expect("PATH is missing");

    for folder in env::split_paths(&path) {
        let candidate = folder.join(program);

        let tested = test_path(&candidate);

        if tested.is_some() {
            return tested;
        }
    }

    None
}

fn find_all_commands(program: &str) -> Vec<std::path::PathBuf> {
    let mut list = Vec::new();

    let path = env::var("PATH").expect("PATH is missing");

    for folder in env::split_paths(&path) {
        let candidate = folder.join(program);

        if let Some(found) = test_path(&candidate) {
            list.push(found);
        }
    }

    list
}
