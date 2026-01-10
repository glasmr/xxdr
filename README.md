## xxdr - A simple xxd clone written in Rust
Contains basic functionality 
```
Usage:
                xxdr [options] [infile [outfile]]
        or
                xxdr -r [-seek offset]  [infile [outfile]]
Options:
        -c cols         format <cols> octets per line. Default 16
        -e              little-endian dump
        -g bytes        number of octets per group in normal output. Default 2 (-e: 4)
        -h help         print this help screen
        -l len          stop after <len> octets
        -r              reverse operation: convert hexdump into binary
        -r -seek off    revert with <off> added to file positions found in hexdump [NOT IMPLEMENTED]
        -s offset       start at <offset> bytes infile offset
        -u              use upper case hex letters [NOT IMPLEMENTED]
        -v              show version information
```
