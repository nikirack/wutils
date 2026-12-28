use clap::{Command, CommandFactory, Parser};
use std::ffi::OsString;
use std::process::{Command as Process, ExitCode};
use std::time::Instant;

#[derive(Parser)]
#[command(name = "time", about = "Run a command and measure its execution time")]
struct Args {
    /// The command and its arguments to run
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    command: Vec<String>,
}

/// The clap definition for this tool, used to build the `wutils` help output.
pub fn command() -> Command {
    Args::command()
}

/// Run the tool. `args` is the full argument list, including the program name.
pub fn run(args: Vec<OsString>) -> ExitCode {
    if args.len() == 1 {
        Args::command().print_help().unwrap();
        return ExitCode::SUCCESS;
    }

    let args = Args::parse_from(args);

    let mut cmd = Process::new(&args.command[0]);
    cmd.args(&args.command[1..]);

    let start = Instant::now();
    let status = match cmd.status() {
        Ok(status) => status,
        Err(err) => {
            eprintln!("time: {}: {}", args.command[0], err);
            return ExitCode::FAILURE;
        }
    };
    let elapsed = start.elapsed();

    eprintln!(
        "real  {}.{:03}s",
        elapsed.as_secs(),
        elapsed.subsec_millis()
    );

    status
        .code()
        .map(|c| ExitCode::from(c as u8))
        .unwrap_or(ExitCode::FAILURE)
}
