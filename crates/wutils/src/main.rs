use clap::Command;
use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

/// A single utility exposed by the `wutils` multicall binary.
struct Tool {
    /// The name the tool is invoked by, e.g. `base64`.
    name: &'static str,
    /// The clap definition, used to build the top level help output.
    command: fn() -> Command,
    /// Runs the tool. Receives the full argument list, including the program name.
    run: fn(Vec<OsString>) -> ExitCode,
}

const TOOLS: &[Tool] = &[
    Tool {
        name: "base64",
        command: base64_tool::command,
        run: base64_tool::run,
    },
    Tool {
        name: "sha256sum",
        command: sha256sum_tool::command,
        run: sha256sum_tool::run,
    },
    Tool {
        name: "time",
        command: time_tool::command,
        run: time_tool::run,
    },
    Tool {
        name: "touch",
        command: touch_tool::command,
        run: touch_tool::run,
    },
    Tool {
        name: "which",
        command: which_tool::command,
        run: which_tool::run,
    },
    Tool {
        name: "qr",
        command: qr_tool::command,
        run: qr_tool::run,
    },
];

fn main() -> ExitCode {
    let mut argv = std::env::args_os();
    let program = argv.next().unwrap_or_default();
    let args: Vec<OsString> = argv.collect();

    // Busybox style: when invoked through a copy or link named after a tool
    // (`base64.exe`, `which.exe`, ...), run that tool directly.
    if let Some(name) = Path::new(&program).file_stem().and_then(|s| s.to_str())
        && let Some(tool) = find_tool(name)
    {
        return (tool.run)(with_program_name(tool.name, args));
    }

    dispatch(args)
}

/// Handles `wutils <command> [args...]`.
fn dispatch(args: Vec<OsString>) -> ExitCode {
    let Some(first) = args.first() else {
        print_help();
        return ExitCode::SUCCESS;
    };

    let name = first.to_string_lossy();

    match name.as_ref() {
        "-h" | "--help" => {
            print_help();
            return ExitCode::SUCCESS;
        }
        "-V" | "--version" => {
            println!("wutils {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        "help" => return help_command(&args[1..]),
        _ => {}
    }

    match find_tool(&name) {
        Some(tool) => (tool.run)(args),
        None => {
            eprintln!("wutils: unknown command '{name}'");
            eprintln!("Run 'wutils --help' to see the available commands.");
            ExitCode::from(2)
        }
    }
}

/// Handles `wutils help [command]`.
fn help_command(args: &[OsString]) -> ExitCode {
    match args
        .first()
        .and_then(|arg| arg.to_str())
        .and_then(find_tool)
    {
        Some(tool) => print_tool_help(tool),
        None => print_help(),
    }

    ExitCode::SUCCESS
}

fn find_tool(name: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|tool| tool.name == name)
}

fn print_help() {
    let mut cmd = Command::new("wutils")
        .version(env!("CARGO_PKG_VERSION"))
        .about("A collection of small command-line utilities for Windows")
        .after_help("Run 'wutils <COMMAND> --help' for more information on a command.");

    for tool in TOOLS {
        cmd = cmd.subcommand((tool.command)());
    }

    cmd.print_help().unwrap();
}

fn print_tool_help(tool: &Tool) {
    let mut cmd = (tool.command)();
    cmd.print_help().unwrap();
}

/// Prepends the program name, which the individual tools expect as `argv[0]`.
fn with_program_name(name: &str, args: Vec<OsString>) -> Vec<OsString> {
    let mut full = Vec::with_capacity(args.len() + 1);
    full.push(OsString::from(name));
    full.extend(args);
    full
}
