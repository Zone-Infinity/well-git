use flate2::bufread::ZlibDecoder;
#[allow(unused_imports)]
use std::env;
#[allow(unused_imports)]
use std::fs;
use std::io::Read;

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");

    let args: Vec<String> = env::args().collect();
    if args[1] == "init" {
        fs::create_dir(".git").unwrap();
        fs::create_dir(".git/objects").unwrap();
        fs::create_dir(".git/refs").unwrap();
        fs::write(".git/HEAD", "ref: refs/heads/main\n").unwrap();
        println!("Initialized git directory");
        return;
    }

    if args[1] == "cat-file" {
        if (args.len() <= 2) {
            println!("Please provide a tag");
            return;
        }

        if (args[2] != "-p") {
            println!("Tag not found");
            return;
        }

        if (args.len() <= 3) {
            println!("Please provide a path to a git repo");
            return;
        }

        let hash = args[3].clone();

        let dir = &hash[0..2];
        let file = &hash[2..];

        let path = format!(".git/objects/{}/{}", dir, file);

        let compressed_bytes = fs::read(path).unwrap();

        let mut decoder = ZlibDecoder::new(compressed_bytes.as_slice());
        let mut decompressed = Vec::new();
        decoder.read_to_end(&mut decompressed).unwrap();

        let null_pos = decompressed.iter().position(|&b| b == 0).unwrap();

        let content = &decompressed[null_pos + 1..];

        print!("{}", String::from_utf8_lossy(content));
        return;
    }

    println!("unknown command: {}", args[1])
}
