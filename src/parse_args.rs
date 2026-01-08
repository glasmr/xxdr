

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
#[allow(unused)]
pub struct ParsedOptions {
    pub num_options: u32,
    pub little_endian: bool, // -e
    pub group_size: Option<u8>, // -g bytes
    pub columns: Option<u8>, // -c cols
    pub len: Option<u32>, // -l len
    pub seek: Option<(Option<char>, u32)>, // -s [+][-] seek
    pub uppercase: bool, // -u
    pub revert: bool, //-r
    pub seek_offset: Option<u32>, //-seek offset (only after -r)
    pub help: bool, // -h
    pub version: bool, //-v

    //unimplemented
    pub autoskip: bool,
    pub bits: bool,
    pub change_encoding: bool,
    pub c_include: bool,
    pub postscript: bool,

    pub infile: Option<String>,
    pub outfile: Option<String>,
}

#[allow(unused)]
impl ParsedOptions {
    pub fn new() -> ParsedOptions {
        ParsedOptions{
            num_options: 0,
            little_endian: false,
            autoskip: false,
            bits: false,
            columns: None, //16
            change_encoding: false,
            group_size: None, //2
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
    pub fn little_endian(&mut self, flag: bool) {
        self.little_endian = flag;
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

#[allow(unused_assignments)]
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
                        //options.autoskip(true);
                        unimplemented!()
                    }
                    "-e" => {
                        options.little_endian(true);
                    }
                    "-b" | "-bits" => {
                        //options.bits(true);
                        unimplemented!()
                    }
                    "-E" | "-EBCDIC" => {
                        //options.change_encoding(true);
                        unimplemented!()
                    }
                    "-h" | "-help" => {
                        options.help(true);
                    }
                    "-i" | "-include" => {
                        //options.c_include(true);
                        unimplemented!()
                    }
                    "-p" | "-ps" | "-postscript" | "-plain" => {
                        //options.postscript(true);
                        unimplemented!()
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
                        unimplemented!()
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
    set_defaults(&mut options);
    options
}

fn set_defaults(args: &mut ParsedOptions) {
    if args.columns == None {
        args.columns = Some(16);
    }
    if args.group_size == None {
        if args.little_endian == true {args.group_size = Some(4);} else {args.group_size = Some(2);}
    }
}

mod tests {
    #[test]
    fn test_parse_args() {
        todo!()
    }
}