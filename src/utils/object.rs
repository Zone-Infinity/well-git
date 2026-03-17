use crate::utils::helper::sha1_hex;
use flate2::bufread::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::fs;
use std::io::{Read, Write};

pub fn store_object(object: &[u8]) -> String {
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

pub fn read_object(hash: &str) -> Vec<u8> {
    let path = format!(".git/objects/{}/{}", &hash[..2], &hash[2..]);
    let compressed = fs::read(path).unwrap();

    let mut decoder = ZlibDecoder::new(compressed.as_slice());
    let mut decompressed = Vec::new();
    decoder.read_to_end(&mut decompressed).unwrap();

    decompressed
}
