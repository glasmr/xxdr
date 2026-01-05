

/*
    xxd -h[elp]
    xxd [options] [infile [outfile]]
    xxd -r[evert] [options] [infile [outfile]]
 */

/*#[derive(Debug)]
pub enum CommandOptions{
    Autoskip, // -a | -autoskip
    Bits, // -b | -bits
    Columns(u8), // -c cols | -cols cols
    ChangeEncoding, // -E | -EBCDIC, change ASCII to EBCDIC
    GroupSize(u8), // -g bytes | -groupsize bytes
    Help, // -h | -help
    CInclude, // -i | -include, create c include file
    Len(u32), // -l len | -len len
    Postscript, // -p | -ps | -postscript | -plain
    Revert, // -r | -revert
    SeekOffset(u32), // -seek offset, only used after revert
    Seek(Option<char>, u32), // -s [+][-]seek
    Uppercase, // -u
    Version, // -v | -version
    Infile(Option<String>),
    Outfile(Option<String>),
}
*/
#[derive(Debug)]
pub struct ParsedOptions {
    pub num_options: u32,
    pub autoskip: bool,
    pub bits: bool,
    pub columns: Option<u8>,
    pub change_encoding: bool,
    pub group_size: Option<u8>,
    pub help: bool,
    pub c_include: bool,
    pub len: Option<u32>,
    pub postscript: bool,
    pub revert: bool,
    pub seek_offset: Option<u32>,
    pub seek: Option<(Option<char>, u32)>,
    pub uppercase: bool,
    pub version: bool,
    pub infile: Option<String>,
    pub outfile: Option<String>,
}

impl ParsedOptions {
    pub fn new() -> ParsedOptions {
        ParsedOptions{
            num_options: 0,
            autoskip: false,
            bits: false,
            columns: None,
            change_encoding: false,
            group_size: None,
            help: false,
            c_include: false,
            len: None,
            postscript: false,
            revert: false,
            seek_offset: None,
            seek: None,
            uppercase: false,
            version: false,
            infile: None,
            outfile: None,
        }
    }

    pub fn autoskip(&mut self, flag: bool) {
        self.autoskip = flag;
        self.num_options += 1;
    }
    pub fn bits(&mut self, flag: bool) {
        self.bits = flag;
        self.num_options += 1;
    }
    pub fn columns(&mut self, flag: u8) {
        self.columns = Some(flag);
        self.num_options += 1;
    }
    pub fn change_encoding(&mut self, flag: bool) {
        self.change_encoding = flag;
        self.num_options += 1;
    }
    pub fn group_size(&mut self, flag: u8) {
        self.group_size = Some(flag);
        self.num_options += 1;
    }
    pub fn help(&mut self, flag: bool) {
        self.help = flag;
        self.num_options += 1;
    }
    pub fn c_include(&mut self, flag: bool) {
        self.c_include = flag;
        self.num_options += 1;
    }
    pub fn len(&mut self, flag: u32) {
        self.len = Some(flag);
        self.num_options += 1;
    }
    pub fn postscript(&mut self, flag: bool) {
        self.postscript = flag;
        self.num_options += 1;
    }
    pub fn revert(&mut self, flag: bool) {
        self.revert = flag;
        self.num_options += 1;
    }
    pub fn seek_offset(&mut self, flag: u32) {
        self.seek_offset = Some(flag);
        self.num_options += 1;
    }
    pub fn seek(&mut self, char: Option<char>, offset: u32) {
        self.seek = Some((char, offset));
        self.num_options += 1;
    }
    pub fn uppercase(&mut self, flag: bool) {
        self.uppercase = flag;
        self.num_options += 1;
    }
    pub fn version(&mut self, flag: bool) {
        self.version = flag;
        self.num_options += 1;
    }
    pub fn infile(&mut self, flag: String) {
        self.infile = Some(flag);
        self.num_options += 1;
    }
    pub fn outfile(&mut self, flag: String) {
        self.outfile = Some(flag);
        self.num_options += 1;
    }

}

pub fn parse_args(raw_args: Vec<String>) -> ParsedOptions {
    let mut options: ParsedOptions = ParsedOptions::new();
    let mut args_itr = raw_args.iter().skip(1).peekable();
    while let Some(mut itr) = args_itr.next() {
        if itr.chars().nth(0).unwrap() == '-' {
            match itr.as_str() {
                "-c" | "-cols" | "-g" | "-groupsize" | "-l" | "-len" | "-s" => {
                    match itr.as_str() {
                        "-c" | "-cols" => {
                            itr = args_itr.next().unwrap();
                            options.columns(itr.parse::<u8>().unwrap_or_else(
                                |err| {
                                    panic!("{err}: failed to parse columns argument")
                                }
                            ))
                        }
                        "-g" | "-groupsize" => {
                            itr = args_itr.next().unwrap();
                            options.group_size(itr.parse::<u8>().unwrap_or_else(
                                |err| {
                                    panic!("{err}: failed to parse groupsize argument")
                                }
                            ));
                        }
                        "-l" | "-len" => {
                            itr = args_itr.next().unwrap();
                            options.len(itr.parse::<u32>().unwrap_or_else(
                                |err| {
                                    panic!("{err}: failed to parse length argument")
                                }
                            ));
                        }
                        "-s" => {
                            itr = args_itr.next().unwrap();
                            let first_char = itr.chars().nth(0).unwrap();
                            if first_char == '-' || first_char == '+' {
                                itr = args_itr.next().unwrap();
                                options.seek(Some(first_char), itr.parse::<u32>().unwrap_or_else(
                                    |err| {
                                        panic!("{err}: failed to parse seek argument")
                                    }
                                ));
                            } else {
                                options.seek(None, itr.parse::<u32>().unwrap_or_else(
                                    |err| {
                                        panic!("{err}: failed to parse seek argument")
                                    }
                                ));
                            }
                        }
                        _ => unreachable!()
                    }
                }
                _ => match itr.as_str() {
                    "-a" | "-autoskip" => {
                        options.autoskip(true);
                    }
                    "-b" | "-bits" => {
                        options.bits(true);
                    }
                    "-E" | "-EBCDIC" => {
                        options.change_encoding(true);
                    }
                    "-h" | "-help" => {
                        options.help(true);
                    }
                    "-i" | "-include" => {
                        options.c_include(true);
                    }
                    "-p" | "-ps" | "-postscript" | "-plain" => {
                        options.postscript(true);
                    }
                    "-r" | "-revert" => {
                        options.revert(true);
                        if args_itr.peek().unwrap().as_str() == "-seek" {
                            args_itr.next();
                            itr = args_itr.next().unwrap();
                            options.seek_offset(itr.parse::<u32>().unwrap_or_else(
                                |err| {
                                    panic!("{err}: failed to parse seek argument")
                                }
                            ));
                        }
                    }
                    "-u" => {
                        options.uppercase(true);
                    }
                    "-v" | "-version" => {
                        options.version(true);
                    }
                    _ => panic!("Invalid argument: {}", itr)
                }
            }
        } else {
            options.infile(itr.clone());
            if args_itr.peek() != None {
                itr = args_itr.next().unwrap();
                options.outfile(itr.clone());
            }
        }
    }
    options
}

mod tests {
    #[test]
    fn test_parse_args() {
        todo!()
    }
}