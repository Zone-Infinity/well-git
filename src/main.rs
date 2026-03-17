use flate2::bufread::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;
use sha1::{Digest, Sha1};
use std::env;
use std::fs;
use std::io::{Read, Write};

fn init() {
    fs::create_dir(".git").unwrap();
    fs::create_dir(".git/objects").unwrap();
    fs::create_dir(".git/refs").unwrap();
    fs::write(".git/HEAD", "ref: refs/heads/main\n").unwrap();
    println!("Initialized git directory");
}

fn sha1_hex(data: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

fn store_object(object: &[u8]) -> String {
    let hash = sha1_hex(object);

    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(object).unwrap();
    let compressed = encoder.finish().unwrap();

    let dir = format!(".git/objects/{}", &hash[..2]);
    fs::create_dir_all(&dir).unwrap();

    let path = format!("{}/{}", dir, &hash[2..]);
    fs::write(path, compressed).unwrap();

    hash
}

fn read_object(hash: &str) -> Vec<u8> {
    let path = format!(".git/objects/{}/{}", &hash[..2], &hash[2..]);
    let compressed = fs::read(path).unwrap();

    let mut decoder = ZlibDecoder::new(compressed.as_slice());
    let mut decompressed = Vec::new();
    decoder.read_to_end(&mut decompressed).unwrap();

    decompressed
}

fn hex_to_bytes(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

fn cat_file(args: &[String]) {
    if args.len() < 2 || args[0] != "-p" {
        println!("Usage: cat-file -p <hash>");
        return;
    }

    let object = read_object(&args[1]);
    let null_pos = object.iter().position(|&b| b == 0).unwrap();
    let content = &object[null_pos + 1..];

    print!("{}", String::from_utf8_lossy(content));
}

fn hash_object(args: &[String]) -> String {
    if args.len() < 2 || args[0] != "-w" {
        panic!("Usage: hash-object -w <file>");
    }

    let content = fs::read(&args[1]).unwrap();

    let header = format!("blob {}\0", content.len());
    let mut object = header.into_bytes();
    object.extend(content);

    store_object(&object)
}

fn ls_tree(args: &[String]) {
    if args.is_empty() {
        println!("Usage: ls-tree [--name-only] <hash>");
        return;
    }

    let name_only = args[0] == "--name-only";
    let hash = if name_only { &args[1] } else { &args[0] };

    let object = read_object(hash);
    let header_end = object.iter().position(|&b| b == 0).unwrap();
    let content = &object[header_end + 1..];

    let mut i = 0;

    while i < content.len() {
        let null_pos = content[i..].iter().position(|&b| b == 0).unwrap() + i;

        let entry = std::str::from_utf8(&content[i..null_pos]).unwrap();
        let mut parts = entry.split(' ');

        let mode = parts.next().unwrap();
        let name = parts.next().unwrap();

        let sha_start = null_pos + 1;
        let sha_end = sha_start + 20;

        if name_only {
            println!("{}", name);
        } else {
            print!("{} ", mode);

            if mode == "40000" {
                print!("tree ");
            } else {
                print!("blob ");
            }

            for b in &content[sha_start..sha_end] {
                print!("{:02x}", b);
            }

            println!("\t{}", name);
        }

        i = sha_end;
    }
}

fn write_tree(path: &str) -> String {
    let mut entries: Vec<(String, String, String)> = Vec::new();

    for entry in fs::read_dir(path).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();

        if name == ".git" {
            continue;
        }

        let full_path = entry.path();

        let (mode, hash) = if entry.file_type().unwrap().is_dir() {
            ("40000".to_string(), write_tree(full_path.to_str().unwrap()))
        } else {
            (
                "100644".to_string(),
                hash_object(&["-w".to_string(), full_path.to_str().unwrap().to_string()]),
            )
        };

        entries.push((mode, name, hash));
    }

    entries.sort_by(|a, b| a.1.cmp(&b.1));

    let mut payload = Vec::new();

    for (mode, name, hash) in &entries {
        payload.extend(mode.as_bytes());
        payload.push(b' ');
        payload.extend(name.as_bytes());
        payload.push(0);
        payload.extend(hex_to_bytes(hash));
    }

    let header = format!("tree {}\0", payload.len());
    let mut object = header.into_bytes();
    object.extend(payload);

    store_object(&object)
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
        "hash-object" => println!("{}", hash_object(&args[2..])),
        "ls-tree" => ls_tree(&args[2..]),
        "write-tree" => println!("{}", write_tree(".")),
        cmd => println!("unknown command: {}", cmd),
    }
}
