use std::io::Write;
use std::path::Path;
use crate::parse_args::ParsedOptions;


pub fn revert(buffer: &[u8], options: &ParsedOptions) {
    let buf = if options.seek_offset == None {buffer} else {
        buffer[options.seek_offset.unwrap() as usize..].as_ref()
    };
    let mut output_buf: Vec<u8> = Vec::with_capacity(buf.len() / 2);
    let mut line: Vec<u8> = Vec::new();

    for byte in buf {
        if *byte == b'\n' {
            output_buf.append(&mut process_line(&line));
            line.clear();
            continue;
        }
        line.push(*byte);
    }
    if options.outfile == None {
        output_stdout(&output_buf)
    } else {
        match output_to_file(&output_buf, options.outfile.as_ref().unwrap()) {
            Err(e) => panic!("Error writing file: {}", e),
            Ok(_) => {}
        }
    }
}

fn process_line(line: &Vec<u8>) -> Vec<u8> {
    let mut line_str = String::from_utf8(line.clone()).unwrap_or_else(|err| {
        panic!("UTF8 error: {err}");
    });
    println!("{}", line_str);
    let mut split_str = line_str.split(": ").collect::<Vec<&str>>();
    line_str = split_str[1].to_string();
    split_str = line_str.split("  ").collect::<Vec<&str>>();
    line_str = split_str[0].to_string();
    line_str.retain(|c| c != ' ');
    println!("{}", line_str);
    hex::decode(line_str.as_bytes()).unwrap_or_else(|err| {panic!("Decoding error: {err}")})
}


pub fn output_stdout(output: &Vec<u8>) {
    std::io::stdout().write_all(output).expect("Write to stdout failed");
}
pub fn output_to_file(output: &Vec<u8>, path: &String) -> std::io::Result<()> {
    let path = Path::new(path);
    let mut file: std::fs::File;
    match std::fs::File::open(path) {
        Err(e) => {
            match e.kind() {
                std::io::ErrorKind::NotFound => {file = std::fs::File::create(path).expect("Failed to create file")},
                _ => {panic!("Failed to open or create file: {e}")}
            }
        }
        Ok(_file) => {file = _file}
    }
    file.write_all(output)
}


