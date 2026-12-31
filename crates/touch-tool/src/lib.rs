use clap::{Command, CommandFactory, Parser};
use std::ffi::OsString;
use std::fs::{FileTimes, OpenOptions, set_times};
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::SystemTime;

#[derive(Parser)]
#[command(name = "touch", about = "Create files or update their timestamps")]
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

    let Args {
        access,
        modify,
        no_create,
        files,
    } = Args::parse_from(args);

    let now = SystemTime::now();

    for file in files {
        if let Err(e) = touch(&file, now, access, modify, no_create) {
            eprintln!("touch: {}: {e}", file.display());
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}

fn touch(
    file: &Path,
    now: SystemTime,
    access: bool,
    modify: bool,
    no_create: bool,
) -> io::Result<()> {
    if !file.exists() {
        if no_create {
            return Ok(());
        }

        OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(file)?;
    }

    let mut times = FileTimes::new();
    if access || !modify {
        times = times.set_accessed(now);
    }
    if modify || !access {
        times = times.set_modified(now);
    }

    set_times(file, times)
}
