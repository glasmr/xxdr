mod parse_args;
mod output;
mod revert;

use std::{
    env,
    fs,
    io,
    io::{Read}
};
use parse_args::*;
use output::*;
use crate::revert::revert;

fn main() {
    let args: Vec<String> = env::args().collect();
    //dbg!(&args);
    let parsed_args: ParsedOptions = parse_args(args);

    //dbg!(&parsed_args);

    let mut buffer: Vec<u8> = Vec::new();
    if parsed_args.infile == None {
        io::stdin().read_to_end(&mut buffer).unwrap_or_else(|err| {
            panic!("Error reading from STDIN: {}", err);
        });
    } else {
        let file_path = &parsed_args.infile.as_ref().unwrap();
        buffer = fs::read(file_path).unwrap_or_else(|err| {
            panic!("Error reading file {}\nError: {}", file_path, err);
        });
    }

    if parsed_args.revert == false {
        let output: Vec<String> = build_output(&buffer, &parsed_args);
        if &parsed_args.outfile == &None {
            match display_output(&output) {
                Err(e) => {
                    match e.kind() {
                        io::ErrorKind::BrokenPipe => {}
                        _ => {panic!("STDOUT Error: {e}")}
                    }
                }
                Ok(_) => {}
            }
        } else {
            match output_to_file(&output, &parsed_args.outfile.as_ref().unwrap()) {
                Err(e) => {panic!("IO Error: {e}")}
                Ok(_) => {}
            }
        }
    } else {
        revert(&buffer, &parsed_args)
    }
}
