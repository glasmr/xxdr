use std::io::{Seek, Write};
use std::path::Path;
use crate::parse_args::ParsedOptions;

pub fn build_output(buffer: &Vec<u8>, options: &ParsedOptions) -> Vec<String> {
    let mut byte_offset: u32 = 0;
    let len: Option<u32> = options.len;
    let mut buf = if options.seek == None {buffer} else {
        byte_offset = options.seek.unwrap().1;
        &buffer[options.seek.unwrap().1 as usize..]
    };
    buf = if len == None {buf} else {&buf[0..len.unwrap() as usize]};
    let mut lines: Vec<String> = Vec::new();
    let line_offset: u32 = options.columns.unwrap() as u32;
    let chunks = buf.chunks(options.columns.unwrap() as usize);

    for chunk in chunks {
        let offset_str: String = build_offset_str(byte_offset);
        let byte_str: String = build_byte_str(
            chunk,
            options.little_endian,
            options.group_size.unwrap(),
        );
        let text_str: String =  build_text_str(chunk);
        lines.push(format!("{offset_str}: {byte_str} {text_str}\n"));
        byte_offset += line_offset;
    }
    lines
}
fn build_offset_str(offset: u32) -> String {
    format!("{:0>8x}", offset).to_string()
}
fn build_byte_str(bytes: &[u8], endian: bool, groupsize: u8) -> String {
    let mut byte_str = String::new();
    let grouped_chunk = bytes.chunks(groupsize as usize);
    for chunk in grouped_chunk {
        let mut new_chunk = chunk.to_vec();
        if endian {new_chunk.reverse()};

        for byte in new_chunk {
            byte_str.push_str(format!("{:02x}", byte).as_str());
        }
        byte_str.push(' ');
    }
    byte_str
}
fn build_text_str(bytes: &[u8]) -> String {
    let mut text_str = String::new();
    for byte in bytes {
        text_str.push(if !char::from(*byte).is_ascii_control() {*byte as char} else {'.'});
    }
    text_str
}

pub fn display_output(output: &Vec<String>) -> std::io::Result<()> {
    for line in output {
        std::io::stdout().write_all(line.as_bytes())?;
    }
    Ok(())
}
#[allow(unused)]
pub fn output_to_file(output: &Vec<String>, path: &String) -> std::io::Result<()> {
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
    file.seek(std::io::SeekFrom::Start(0))?;
    for line in output {
        file.write_all(line.as_bytes())?;
    }
    Ok(())
}


