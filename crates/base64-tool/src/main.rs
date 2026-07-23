use clap::{CommandFactory, Parser};
use base64::{engine::general_purpose, Engine};
use std::env;
use std::io::{self, IsTerminal, Read};

#[derive(Parser)]
#[command(
    name = "base64",
    about = "Encode or decode Base64",
)]
struct Args {
    #[arg(short = 'e', long = "encode", group = "mode")]
    encode: bool,

    #[arg(short = 'd', long = "decode", group = "mode")]
    decode: bool,

    /// String to encode/decode (reads from stdin if omitted)
    string: Option<String>,
}

fn main() {
    if env::args().len() == 1 && io::stdin().is_terminal() {
        Args::command().print_help().unwrap();
        return;
    }

    let args = Args::parse();

    let input = match args.string {
        Some(s) => s,
        None => {
            let mut buf = String::new();
            io::stdin().lock().read_to_string(&mut buf).unwrap();
            buf
        }
    };

    let input = input.trim_end_matches(&['\r', '\n']).to_string();

    if args.encode {
        encode(&input);
    } else if args.decode {
        decode(&input);
    }
}

fn encode(string: &str) {
    let encoded = general_purpose::STANDARD.encode(string);
    println!("{}", encoded);
}

fn decode(string: &str) {
    let decoded = general_purpose::STANDARD
        .decode(string)
        .unwrap();
    let text = String::from_utf8(decoded).unwrap();
    println!("{}", text);
}
