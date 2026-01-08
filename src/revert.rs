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
        output_to_file(&output_buf, options.outfile.as_ref().unwrap());
    }
}

fn process_line(line: &Vec<u8>) -> Vec<u8> {
    let mut line_str = String::from_utf8(line.clone()).unwrap_or_else(|err| {
        panic!("UTF8 error: {err}");
    });
    line_str = line_str.trim_start_matches(": ").to_string();
    line_str = line_str.trim_end_matches("  ").to_string();
    line_str.retain(|c| c != ' ');
    Vec::from(line_str.as_bytes())
}


pub fn output_stdout(output: &Vec<u8>) {unimplemented!()}
pub fn output_to_file(output: &Vec<u8>, path: &String) {unimplemented!()}


