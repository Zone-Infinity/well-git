use crate::commands::hash_object::hash_object;
use crate::utils::helper::hex_to_bytes;
use crate::utils::object::store_object;
use std::fs;

pub fn write_tree(path: &str) -> String {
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
