use clap::{CommandFactory, Parser};
use std::env;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(
    name = "which",
    about = "Locate a command in PATH",
    after_help = "Part of the Nikirack Util Collection"
)]
struct Args {
    /// Show all matches
    #[arg(short, long)]
    all: bool,

    /// The command to locate
    command: String,
}

fn test_path(path: &Path) -> Option<PathBuf> {
    if path.extension().is_some() {
        if path.exists() {
            return Some(path.to_path_buf());
        }

    } else {
        let pathext = env::var("PATHEXT")
            .expect("PATHEXT missing");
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
    let path = env::var("PATH")
        .expect("PATH is missing");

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

    let path = env::var("PATH")
        .expect("PATH is missing");

    for folder in env::split_paths(&path) {
        let candidate = folder.join(program);

        match test_path(&candidate) {
            Some(found) => list.push(found),
            None => {}
        }
    }

    list
}

fn main() {
    if env::args().len() == 1 && io::stdin().is_terminal() {
        Args::command().print_help().unwrap();
        return;
    }

    let args = Args::parse();

    if args.all {
        let list = find_all_commands(&args.command);

        if list.is_empty() {
            println!("not found");
            return;
        }

        for prog in list {
            println!("{}", prog.display());
        }
    } else {
        match find_command(&args.command) {
            Some(prog) => println!("{}", prog.display()),
            None => println!("not found"),
        }
    }
} 