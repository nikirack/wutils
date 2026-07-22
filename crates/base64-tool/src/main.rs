use clap::{Parser, ValueEnum, CommandFactory};
use base64::{engine::general_purpose, Engine};
use std::env;

#[derive(Parser)]
#[command(
    name = "base64",
    about = "A simple Base64 encoder and decoder",
)]
struct Args {
    #[arg(value_enum)]
    mode: Mode,

    /// The string to encode or decode
    string: String,
}

#[derive(Clone, ValueEnum)]
enum Mode {
    /// Encode a string into Base64
    #[value(name = "encode", alias = "enc")]
    Encode,

    /// Decode a Base64 string back into text
    #[value(name = "decode", alias = "dec")]
    Decode,
}

fn main() {
    if env::args().len() == 1 {
        Args::command()
            .print_help()
            .unwrap();
        return;
    }

    let args = Args::parse();

    match args.mode {
        Mode::Encode => encode(&args.string),
        Mode::Decode => decode(&args.string),
    }
}

fn encode(string: &str) {
    let encoded = general_purpose::STANDARD.encode(string);
    
    println!("{}", encoded)
}

fn decode(string: &str) {
    let decoded = general_purpose::STANDARD
        .decode(string)
        .unwrap();

    let text = String::from_utf8(decoded).unwrap();

    println!("{}", text);
}