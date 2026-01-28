use std::env;
use std::fs::File;
use std::io::{self, BufReader, Read};
use std::process;

const MIN_LENGTH: usize = 4;

fn main() {
    // 1. Parse arguments
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <filename>", args[0]);
        process::exit(1);
    }

    let filename = &args[1];

    // 2. Open file with error handling
    let file = match File::open(filename) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Error opening file '{}': {}", filename, e);
            process::exit(1);
        }
    };

    // 3. Process the file
    // We use a BufReader for efficiency (reduces syscalls)
    let reader = BufReader::new(file);
    if let Err(e) = find_strings(reader) {
        eprintln!("Error reading file: {}", e);
        process::exit(1);
    }
}

fn find_strings<R: Read>(reader: R) -> io::Result<()> {
    let mut buffer = String::new();
    
    // Iterate over every byte in the input stream
    for byte_result in reader.bytes() {
        let byte = byte_result?;

        if is_printable(byte) {
            // If printable, accumulate it
            buffer.push(byte as char);
        } else {
            // If we hit a non-printable character, check our buffer
            if buffer.len() >= MIN_LENGTH {
                println!("{}", buffer);
            }
            // Reset buffer for the next sequence
            buffer.clear();
        }
    }

    // Edge case: If the file ends with a valid string, print it
    if buffer.len() >= MIN_LENGTH {
        println!("{}", buffer);
    }

    Ok(())
}

// Standard 'strings' logic: 
// 32-126 are standard ASCII printable characters.
// 9 is a Tab, which is usually included.
fn is_printable(byte: u8) -> bool {
    (byte >= 32 && byte <= 126) || byte == b'\t'
}