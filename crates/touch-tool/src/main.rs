use clap::{CommandFactory, Parser};
use filetime::{FileTime, set_file_atime, set_file_mtime, set_file_times};
use std::env;
use std::fs::OpenOptions;
use std::io::{self, IsTerminal};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "touch",
    about = "Create files or update their timestamps"
)]
struct Args {
    /// Change the access timestamp only
    #[arg(short = 'a')]
    access: bool,

    /// Change the modification timestamp only
    #[arg(short = 'm')]
    modify: bool,

    /// Don't create the file if it doesn't exist
    #[arg(short = 'c', long = "no-create")]
    no_create: bool,

    /// Files to touch
    files: Vec<PathBuf>,
}

fn main() -> std::io::Result<()> {
    if env::args().len() == 1 && io::stdin().is_terminal() {
        Args::command().print_help().unwrap();
        return Ok(());
    }

    let args = Args::parse();

    let now = FileTime::now();

    for file in args.files {
        if !file.exists() {
            if args.no_create {
                continue;
            }

            OpenOptions::new()
                .create(true)
                .truncate(false)
                .write(true)
                .open(&file)?;
        }

        if args.access && args.modify {
            set_file_times(&file, now, now)?;
        } else if args.access {
            set_file_atime(&file, now)?;
        } else if args.modify {
            set_file_mtime(&file, now)?;
        } else {
            set_file_times(&file, now, now)?;
        }
    }

    Ok(())
}