use base64::{Engine, engine::general_purpose::STANDARD};
use clap::{Command, CommandFactory, Parser};
use std::ffi::OsString;
use std::io::{self, IsTerminal, Read};
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "base64", about = "Encode or decode Base64")]
struct Args {
    #[arg(short = 'e', long = "encode", group = "mode")]
    encode: bool,

    #[arg(short = 'd', long = "decode", group = "mode")]
    decode: bool,

    /// String to encode/decode (reads from stdin if omitted)
    string: Option<String>,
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

    let input = match args.string {
        Some(s) => s,
        None => {
            let mut buf = String::new();
            io::stdin().lock().read_to_string(&mut buf).unwrap();
            buf
        }
    };

    let input = input.trim_end_matches(['\r', '\n']).to_string();

    if args.encode {
        encode(&input)
    } else if args.decode {
        decode(&input)
    } else {
        eprintln!("Please provide the mode");
        ExitCode::FAILURE
    }
}

fn encode(string: &str) -> ExitCode {
    let encoded = STANDARD.encode(string);
    println!("{}", encoded);

    ExitCode::SUCCESS
}

fn decode(string: &str) -> ExitCode {
    let decoded = match STANDARD.decode(string) {
        Ok(decoded) => decoded,
        Err(_) => {
            eprintln!("The provided input is not valid base64");
            return ExitCode::FAILURE;
        }
    };

    match String::from_utf8(decoded) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        },
        Err(_) => {
            eprintln!("Decoded data is not valid UTF-8");
            ExitCode::FAILURE
        }
    }
}
