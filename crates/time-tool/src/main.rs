use clap::{Parser, CommandFactory};
use std::env;
use std::process::{Command, ExitCode};
use std::time::Instant;

#[derive(Parser)]
#[command(
    name = "time",
    about = "Run a command and measure its execution time",
)]
struct Args {
    /// The command and its arguments to run
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    command: Vec<String>,
}

fn main() -> ExitCode {
    if env::args().len() == 1 {
        Args::command().print_help().unwrap();
        return ExitCode::SUCCESS;
    }

    let args = Args::parse();

    let mut cmd = Command::new(&args.command[0]);
    cmd.args(&args.command[1..]);

    let start = Instant::now();
    let status = cmd.status().expect("failed to execute command");
    let elapsed = start.elapsed();

    eprintln!("real  {}.{:03}s", elapsed.as_secs(), elapsed.subsec_millis());

    status
        .code()
        .map(|c| ExitCode::from(c as u8))
        .unwrap_or(ExitCode::FAILURE)
}
