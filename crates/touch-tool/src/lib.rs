use clap::{Command, CommandFactory, Parser};
use filetime::{FileTime, set_file_atime, set_file_mtime, set_file_times};
use std::ffi::OsString;
use std::fs::OpenOptions;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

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

    let now = FileTime::now();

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
    now: FileTime,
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

    if access && modify {
        set_file_times(file, now, now)?;
    } else if access {
        set_file_atime(file, now)?;
    } else if modify {
        set_file_mtime(file, now)?;
    } else {
        set_file_times(file, now, now)?;
    }

    Ok(())
}
