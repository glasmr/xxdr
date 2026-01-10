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
use revert::revert;

fn main() {
    let args: Vec<String> = env::args().collect();
    //dbg!(&args);
    let parsed_args: ParsedOptions = parse_args(args);

    if parsed_args.help || parsed_args.version {
        if parsed_args.help {
            let usage: String =
                "Usage:\n\t\txxdr [options] [infile [outfile]]\n\tor\n\t\txxdr -r [-seek offset]  [infile [outfile]]\n"
                    .to_string();
            let options = [
                "Options:\n",
                "\t-c cols\t\tformat <cols> octets per line. Default 16\n",
                "\t-e\t\tlittle-endian dump\n",
                "\t-g bytes\tnumber of octets per group in normal output. Default 2 (-e: 4)\n",
                "\t-h help\t\tprint this help screen\n",
                "\t-l len\t\tstop after <len> octets\n",
                "\t-r\t\treverse operation: convert hexdump into binary\n",
                "\t-r -seek off\trevert with <off> added to file positions found in hexdump [NOT IMPLEMENTED]\n",
                "\t-s offset\tstart at <offset> bytes infile offset\n",
                "\t-u\t\tuse upper case hex letters [NOT IMPLEMENTED]\n",
                "\t-v\t\tshow version information\n"
            ].concat();
            print!("{}{}", usage, options);
            return
        } else {
            let pkg_name = env!("CARGO_PKG_NAME");
            let version = env!("CARGO_PKG_VERSION");
            println!("{} v{} by Ross Glasmann", pkg_name, version);
            return
        }
    }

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
