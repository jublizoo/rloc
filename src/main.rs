mod cmd;

use std::env::{current_dir};
use std::fs::{self, read_dir, read_to_string, DirBuilder, File, FileType};
use std::path::PathBuf;
use std::backtrace::Backtrace;
use num_format::{CustomFormat, Grouping, ToFormattedString};
use crate::cmd::*;

enum StartErrInternal {
    #[allow(dead_code)]
    Io(std::io::Error),
}

use StartErrInternal::Io as Io;

#[allow(dead_code)]
struct StartErr {
    err: StartErrInternal,
    bt: Backtrace,
}

impl From<std::io::Error> for StartErr {
    fn from(value: std::io::Error) -> Self {
        let bt = Backtrace::capture();
        dbg!(&value);
        StartErr {
            err: Io(value),
            bt,
        }
    }
}

fn get_file_lines(path: PathBuf) -> Result<u32, std::io::Error> {
    let file_contents = read_to_string(path)?;
    let mut lines = 0;
    for c in file_contents.chars() {
        if c == '\n' {
            lines += 1;
        }
    }

    Ok(lines)
}

fn should_check_file(path_str: &str, langs: &Vec<String>) -> bool {
    for lang in langs {
        if path_str.ends_with(format!(".{lang}").as_str()) {
            return true
        }
    }

    false
}

fn get_loc_name(name: &str, loc: u32) -> String {
    let format = CustomFormat::builder()
        .grouping(Grouping::Standard)
        .separator("_")
        .build().unwrap();

    let fmt_loc = loc.to_formatted_string(&format);
    format!("{name}_({fmt_loc})")
}

static OUTPUT_FOLDER_NAME: &str = "loc";

fn generate_loc(
    proj_root: &PathBuf, read_from: PathBuf, output_in: PathBuf, valid_exts: &Vec<String>
) -> Result<u32, StartErr> {
    // We compare pathbufs so they must be the same path type.
    assert!(proj_root.is_relative() == read_from.is_relative());

    let dir_iter = read_dir(read_from.clone())?;
    let mut total_lines = 0;
    let in_root = read_from.to_str().unwrap() == proj_root.to_str().unwrap();
    
    for dir_res in dir_iter {
        let entry = dir_res?;
        let entry_path = entry.path();
        let entry_path_str = entry_path.to_str().expect("Failed to unwrap string");
        let entry_name = entry.file_name();
        let entry_type: FileType = entry.file_type()?;
        let Some(entry_name_str) = entry_name.to_str() else {
            continue;
        };

        if in_root && entry_name_str == OUTPUT_FOLDER_NAME {
            continue;
        }

        if entry_type.is_file() {
            if !should_check_file(entry_path_str, &valid_exts) {
                continue;
            }

            let Ok(lines) = get_file_lines(entry_path.clone()) else {
                println!("Failed to get lines for {entry_path_str}");
                continue;
            };

            let loc_filename = get_loc_name(entry_name_str, lines);
            let loc_path = output_in.join(loc_filename);
            File::create_new(loc_path)?;
            total_lines += lines;
        } 

        if entry_type.is_dir() {
            let builder = DirBuilder::new();
            let loc_subdir = output_in.join(entry_name);
            builder.create(&loc_subdir)?;

            let lines = generate_loc(&proj_root, entry.path(), loc_subdir, &valid_exts)?;
            total_lines += lines;
        }
    }

    // Top level output folder should just be named `OUTPUT_FOLDER_NAME`
    let output_name = if in_root { OUTPUT_FOLDER_NAME } else {
        read_from
            .file_name() 
            .expect("Failed to get dir_name") 
            .to_str() 
            .unwrap()
    };
    let output_name_loc = get_loc_name(output_name, total_lines);
    let new_output_path = output_in.parent().unwrap().join(output_name_loc.clone());

    fs::rename(output_in, new_output_path)?;

    Ok(total_lines)
}

fn main() {
    let args = parse_args();
    let root_path = args.root;
    let valid_exts = &args.language;

    let base_path = root_path.clone();
    let gen_dir = root_path.join(OUTPUT_FOLDER_NAME);
    let builder = DirBuilder::new();
    builder.create(&gen_dir).expect("Failed to create 'loc' dir");

    if let Err(_) = generate_loc(&root_path, base_path, gen_dir, valid_exts) {
        println!("Encountered some error");
    }
}
