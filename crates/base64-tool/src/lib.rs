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
        println!("{}", encode(&input));
        ExitCode::SUCCESS
    } else if args.decode {
        match decode(&input) {
            Ok(text) => {
                print!("{text}");
                ExitCode::SUCCESS
            }
            Err(DecodeError::InvalidBase64) => {
                eprintln!("The provided input is not valid base64");
                ExitCode::FAILURE
            }
            Err(DecodeError::InvalidUtf8) => {
                eprintln!("Decoded data is not valid UTF-8");
                ExitCode::FAILURE
            }
        }
    } else {
        eprintln!("Please provide the mode");
        ExitCode::FAILURE
    }
}

#[derive(Debug, PartialEq, Eq)]
enum DecodeError {
    InvalidBase64,
    InvalidUtf8,
}

fn encode(input: &str) -> String {
    STANDARD.encode(input)
}

fn decode(input: &str) -> Result<String, DecodeError> {
    let decoded = STANDARD
        .decode(input)
        .map_err(|_| DecodeError::InvalidBase64)?;

    String::from_utf8(decoded).map_err(|_| DecodeError::InvalidUtf8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_empty_input() {
        assert_eq!(encode(""), "");
    }

    #[test]
    fn encodes_known_values() {
        assert_eq!(encode("hello"), "aGVsbG8=");
        assert_eq!(encode("hello world"), "aGVsbG8gd29ybGQ=");
        assert_eq!(encode("hello ✓"), "aGVsbG8g4pyT");
    }

    #[test]
    fn decodes_empty_input() {
        assert_eq!(decode("").unwrap(), "");
    }

    #[test]
    fn decodes_known_values() {
        assert_eq!(decode("aGVsbG8=").unwrap(), "hello");
        assert_eq!(decode("aGVsbG8gd29ybGQ=").unwrap(), "hello world");
        assert_eq!(decode("aGVsbG8g4pyT").unwrap(), "hello ✓");
    }

    #[test]
    fn round_trips_text() {
        let inputs = [
            "",
            "a",
            "hello",
            "hello world",
            "line 1\nline 2",
            "✓",
            "hello ✓",
        ];

        for input in inputs {
            assert_eq!(decode(&encode(input)).unwrap(), input);
        }
    }

    #[test]
    fn rejects_invalid_base64() {
        assert_eq!(decode("not base64!"), Err(DecodeError::InvalidBase64));
        assert_eq!(decode("aGVsbG8"), Err(DecodeError::InvalidBase64));
        assert_eq!(decode("a"), Err(DecodeError::InvalidBase64));
    }

    #[test]
    fn rejects_non_utf8_decoded_data() {
        assert_eq!(decode("/w=="), Err(DecodeError::InvalidUtf8));
    }
}
