use clap::{Command, CommandFactory, Parser, ValueEnum};
use std::ffi::OsString;
use std::io::{self, IsTerminal, Read};
use std::process::ExitCode;
use qrcode::QrCode;

mod renderer;

#[derive(Parser)]
#[command(
    name = "qr",
    about = "Generate QR codes in your terminal",
)]
struct Args {
    /// Text or URL to encode (reads stdin if omitted)
    text: Option<String>,

    /// Terminal background theme
    #[arg(long, value_enum, default_value_t = Theme::Dark)]
    theme: Theme,

    /// Disable the QR border
    #[arg(long)]
    no_border: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum Theme {
    Dark,
    Light,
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

    let input = match args.text {
        Some(text) => text,
        None => {
            let mut buf = String::new();
            if let Err(e) = io::stdin().lock().read_to_string(&mut buf) {
                eprintln!("qr: failed to read stdin: {e}");
                return ExitCode::FAILURE;
            }
            buf
        }
    };


    if input.is_empty() {
        eprintln!("qr: input cannot be empty");
        return ExitCode::FAILURE;
    }



    let input = input.trim_end_matches(['\r', '\n']);

    generate(input, args.theme, !args.no_border)
}

fn generate(input: &str, theme: Theme, border: bool) -> ExitCode {
    let qr = match QrCode::new(input) {
        Ok(qr) => qr,
        Err(e) => {
            eprintln!("qr: failed to generate QR code: {e}");
            return ExitCode::FAILURE;
        }
    };

    let inverted = matches!(theme, Theme::Dark);
    let rendered = renderer::render(&qr, inverted);

    if border && !rendered.is_empty() {
        let width = rendered[0].chars().count();

        let border_ch = if matches!(theme, Theme::Dark) {
            "█"
        } else {
            " "
        }; 

        let thich_border_ch = border_ch.repeat(2);

        println!("{}", border_ch.repeat(width+4));

        for row in &rendered {
            println!("{thich_border_ch}{row}{thich_border_ch}");
        }

        println!("{}", border_ch.repeat(width+4));
    } else {
        for row in &rendered {
            println!("{row}");
        }
    }

    ExitCode::SUCCESS
}
