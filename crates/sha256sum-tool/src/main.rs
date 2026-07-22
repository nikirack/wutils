use clap::{CommandFactory, Parser};
use sha2::{Digest, Sha256};
use std::env;
use std::fs::File;
use std::io::{self, IsTerminal, Read};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "sha256sum",
    about = "Compute SHA256 hash of files",
)]
struct Args {
    /// Files to hash
    files: Vec<PathBuf>,
}

fn hash_reader<R: Read>(mut reader: R) -> String {
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = reader.read(&mut buf).unwrap_or(0);
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let hash = hasher.finalize();
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    if env::args().len() == 1 && io::stdin().is_terminal() {
        Args::command().print_help().unwrap();
        return;
    }

    let args = Args::parse();

    if args.files.is_empty() {
        let hash = hash_reader(io::stdin().lock());
        println!("{hash}  -");
    } else {
        for path in &args.files {
            match File::open(path) {
                Ok(file) => {
                    let hash = hash_reader(file);
                    let name = path.file_name().unwrap_or(path.as_os_str()).to_string_lossy();
                    println!("{hash}  {name}");
                }
                Err(e) => {
                    let name = path.file_name().unwrap_or(path.as_os_str()).to_string_lossy();
                    eprintln!("sha256sum: {name}: {e}");
                }
            }
        }
    }
}
