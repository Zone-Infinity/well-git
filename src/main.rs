use flate2::bufread::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;
use sha1::{Digest, Sha1};
#[allow(unused_imports)]
use std::env;
#[allow(unused_imports)]
use std::fs;
use std::io::{Read, Write};

fn init() {
    fs::create_dir(".git").unwrap();
    fs::create_dir(".git/objects").unwrap();
    fs::create_dir(".git/refs").unwrap();
    fs::write(".git/HEAD", "ref: refs/heads/main\n").unwrap();
    println!("Initialized git directory");
}

fn cat_file(args: &[String]) {
    if args.len() == 0 {
        println!("Please provide a tag");
        return;
    }

    if args[0] != "-p" {
        println!("Tag not found");
        return;
    }

    if args.len() == 1 {
        println!("Please provide a path to a git repo");
        return;
    }

    let hash = &args[1];
    let path = format!(".git/objects/{}/{}", &hash[0..2], &hash[2..]);

    let compressed_bytes = fs::read(path).unwrap();

    let mut decoder = ZlibDecoder::new(compressed_bytes.as_slice());
    let mut decompressed = Vec::new();
    decoder.read_to_end(&mut decompressed).unwrap();

    let null_pos = decompressed.iter().position(|&b| b == 0).unwrap();

    let content = &decompressed[null_pos + 1..];

    print!("{}", String::from_utf8_lossy(content));
}

fn hash_object(args: &[String]) {
    if args.len() == 0 {
        println!("Please provide a tag");
        return;
    }

    if args[0] != "-w" {
        println!("Tag not found");
        return;
    }

    if args.len() == 1 {
        println!("Please provide a path to file");
        return;
    }

    let file_content = fs::read_to_string(&args[1]).unwrap();

    let header = format!("blob {}\0", file_content.len());
    let mut object = header.into_bytes();
    object.extend(file_content.as_bytes());

    let mut hasher = Sha1::new();
    hasher.update(&object);
    let hash = format!("{:x}", hasher.finalize());

    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&object).unwrap();
    let compressed = encoder.finish().unwrap();

    let object_dir = format!(".git/objects/{}", &hash[0..2]);
    fs::create_dir_all(&object_dir).unwrap();

    let path = format!("{}/{}", object_dir, &hash[2..]);
    fs::write(path, compressed).unwrap();

    println!("{}", hash);
}

fn ls_tree(args: &[String]) {
    if args.len() == 0 {
        println!("Please provide a tag");
        return;
    }

    let name_only = args[0] == "--name-only";

    let hash = if name_only { &args[1] } else { &args[0] };

    let path = format!(".git/objects/{}/{}", &hash[0..2], &hash[2..]);

    let compressed_bytes = fs::read(path).unwrap();

    let mut decoder = ZlibDecoder::new(compressed_bytes.as_slice());
    let mut decompressed = Vec::new();
    decoder.read_to_end(&mut decompressed).unwrap();

    let null_pos = decompressed.iter().position(|&b| b == 0).unwrap();
    let content = &mut decompressed[null_pos + 1..].iter();

    let mut header = String::new();
    loop {
        let next = content.next();
        if (next.is_none()) {
            break;
        }

        let some = next.unwrap();

        if (*some == 0) {
            let mut split = header.split(" ");

            let mode = split.next().unwrap();
            if !name_only {
                print!("{} ", mode);
            }
            print!("{}", split.next().unwrap());

            if !name_only {
                print!(" ");
            }
            for i in 0..20 {
                let hash_c = content.next().unwrap();
                if !name_only {
                    print!("{:02x}", hash_c)
                }
            }

            println!();
            header = String::new();
            continue;
        }
        header.push(*some as char);
    }
}
fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("No command provided");
        return;
    }

    match args[1].as_str() {
        "init" => init(),
        "cat-file" => cat_file(&args[2..]),
        "hash-object" => hash_object(&args[2..]),
        "ls-tree" => ls_tree(&args[2..]),
        cmd => println!("unknown command: {}", cmd),
    }
}
