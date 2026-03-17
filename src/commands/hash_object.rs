use crate::utils::object::store_object;
use std::fs;

pub fn hash_object(args: &[String]) -> String {
    if args.len() < 2 || args[0] != "-w" {
        panic!("Usage: hash-object -w <file>");
    }

    let content = fs::read(&args[1]).unwrap();

    let header = format!("blob {}\0", content.len());
    let mut object = header.into_bytes();
    object.extend(content);

    store_object(&object)
}
