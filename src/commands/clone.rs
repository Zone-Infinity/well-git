use crate::utils::object::{read_object, store_object};
use flate2::read::ZlibDecoder;
use reqwest::blocking::Client;
use std::fs;
use std::io::{Cursor, Read};

pub fn clone_repo(url: &str, dir: &str) {
    fs::create_dir_all(dir).unwrap();
    std::env::set_current_dir(dir).unwrap();

    crate::commands::init::init();

    let head = discover_head(url);
    let response = fetch_pack(url, &head);

    let pack = extract_pack(&response);

    unpack_pack(&pack);

    checkout_commit(&head, ".");
}

fn discover_head(url: &str) -> String {
    let url = format!("{}/info/refs?service=git-upload-pack", url);

    let text = reqwest::blocking::get(url).unwrap().text().unwrap();

    for line in text.lines() {
        if line.contains("HEAD") {
            return line[4..44].to_string();
        }
    }

    panic!("HEAD not found");
}

fn fetch_pack(url: &str, head: &str) -> Vec<u8> {
    let url = format!("{}/git-upload-pack", url);

    let body = format!(
        "0032want {} multi_ack_detailed side-band-64k thin-pack ofs-delta\n00000009done\n",
        head
    );

    let client = Client::new();

    let resp = client
        .post(url)
        .header("Content-Type", "application/x-git-upload-pack-request")
        .header("Accept", "application/x-git-upload-pack-result")
        .body(body)
        .send()
        .unwrap()
        .bytes()
        .unwrap();

    resp.to_vec()
}

fn extract_pack(data: &[u8]) -> Vec<u8> {
    let mut i = 0;
    let mut saw_nak = false;
    let mut out = Vec::new();

    while i + 4 <= data.len() {
        let len = usize::from_str_radix(std::str::from_utf8(&data[i..i + 4]).unwrap(), 16).unwrap();

        i += 4;

        if len == 0 {
            continue;
        }

        let payload_len = len - 4;

        if i + payload_len > data.len() {
            break;
        }

        let payload = &data[i..i + payload_len];

        if !saw_nak {
            if payload == b"NAK\n" {
                saw_nak = true;
            }
            i += payload_len;
            continue;
        }

        if payload.len() > 1 {
            let band = payload[0];

            if band == 1 {
                out.extend_from_slice(&payload[1..]);
            }
        }

        i += payload_len;
    }

    out
}

fn unpack_pack(data: &[u8]) {
    let start = data
        .windows(4)
        .position(|w| w == b"PACK")
        .expect("PACK header not found");

    let mut cursor = Cursor::new(&data[start..]);

    let mut header = [0u8; 4];
    cursor.read_exact(&mut header).unwrap();

    let _version = read_u32(&mut cursor);
    let count = read_u32(&mut cursor);

    for _ in 0..count {
        unpack_object(&mut cursor);
    }
}

fn read_u32<R: Read>(r: &mut R) -> u32 {
    let mut buf = [0u8; 4];
    r.read_exact(&mut buf).unwrap();
    u32::from_be_bytes(buf)
}

fn unpack_object<R: Read>(cursor: &mut R) {
    let mut first = [0u8; 1];
    cursor.read_exact(&mut first).unwrap();

    let obj_type = (first[0] >> 4) & 0x7;

    let mut _size = (first[0] & 0x0f) as usize;
    let mut shift = 4;

    if first[0] & 0x80 != 0 {
        loop {
            let mut b = [0u8; 1];
            cursor.read_exact(&mut b).unwrap();

            _size |= ((b[0] & 0x7f) as usize) << shift;
            shift += 7;

            if b[0] & 0x80 == 0 {
                break;
            }
        }
    }

    let mut z = ZlibDecoder::new(cursor);

    let mut data = Vec::new();
    z.read_to_end(&mut data).unwrap();

    let type_str = match obj_type {
        1 => "commit",
        2 => "tree",
        3 => "blob",
        _ => panic!("unsupported object type"),
    };

    let header = format!("{} {}\0", type_str, data.len());

    let mut object = header.into_bytes();
    object.extend(data);

    store_object(&object);
}

fn checkout_commit(commit: &str, path: &str) {
    let obj = read_object(commit);

    let text = String::from_utf8_lossy(&obj);

    let mut tree_sha = "";

    for line in text.lines() {
        if line.starts_with("tree ") {
            tree_sha = &line[5..];
            break;
        }
    }

    checkout_tree(tree_sha, path);
}

fn checkout_tree(tree: &str, base: &str) {
    let obj = read_object(tree);

    let null = obj.iter().position(|&b| b == 0).unwrap();
    let content = &obj[null + 1..];

    let mut i = 0;

    while i < content.len() {
        let name_end = content[i..].iter().position(|&b| b == 0).unwrap() + i;

        let entry = std::str::from_utf8(&content[i..name_end]).unwrap();

        let mut parts = entry.split(' ');

        let mode = parts.next().unwrap();
        let name = parts.next().unwrap();

        let sha_start = name_end + 1;
        let sha_end = sha_start + 20;

        let sha = content[sha_start..sha_end]
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect::<String>();

        let path = format!("{}/{}", base, name);

        if mode == "40000" {
            fs::create_dir_all(&path).unwrap();
            checkout_tree(&sha, &path);
        } else {
            let blob = read_object(&sha);
            let null = blob.iter().position(|&b| b == 0).unwrap();
            fs::write(&path, &blob[null + 1..]).unwrap();
        }

        i = sha_end;
    }
}
