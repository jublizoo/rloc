use std::io;
use std::env::current_dir;
use std::path::Path;
use std::{env::args, path::PathBuf};
use std::ffi::OsString;
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct InputArgs {
    /// Accepted extension names
    #[arg(short, long)]
    exts: Vec<String>,

    /// Where to run and place LOC dir
    #[arg(short, long)]
    root: Option<PathBuf>,
}

#[derive(Debug)]
pub struct  Args {
    pub language: Vec<String>,
    pub root: PathBuf,
}

pub enum ParseError {
    IoError,
}

impl From<io::Error> for ParseError {
    fn from(_: io::Error) -> Self {
        Self::IoError
    }
}

fn finalize_root(root: Option<PathBuf>) -> io::Result<PathBuf> {
    Ok(root.unwrap_or(
        current_dir()?
    ))
}

fn finalize_exts(exts: Vec<String>) -> Vec<String> {
    if exts.len() == 0 {
        vec![String::from("rs")]
    } else {
        exts
    }
}

impl InputArgs {
    fn finalize(self) -> Result<Args, ParseError> {
        Ok(Args {
            language: finalize_exts(self.exts),
            root: finalize_root(self.root)?,
        })
    }
}

pub fn parse_args() -> Args {
    let args = InputArgs::parse();
    match args.finalize() {
        Ok(args) => args,
        Err(_) => {
            println!("IO Error, exiting.");
            std::process::exit(0)
        }
    }
}
