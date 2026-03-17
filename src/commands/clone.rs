use git2::Repository;
use std::path::Path;

pub fn clone_repo(url: &str, dir: &str) {
    let path = Path::new(dir);

    match Repository::clone(url, path) {
        Ok(_) => {
            println!("Repository cloned into {}", dir);
        }
        Err(e) => {
            eprintln!("clone failed: {}", e);
            std::process::exit(1);
        }
    }
}


// use flate2::read::ZlibDecoder;
// use reqwest::blocking::Client;
// use sha1::{Digest, Sha1};
// use std::fs;
// use std::io::{Cursor, Read, Write};
// use std::path::Path;
//
// pub fn clone_repo(url: &str, dir: &str) {
//     fs::create_dir_all(format!("{dir}/.git/objects")).unwrap();
//     fs::create_dir_all(format!("{dir}/.git/refs")).unwrap();
//     fs::write(format!("{dir}/.git/HEAD"), "ref: refs/heads/main\n").unwrap();
//
//     let refs = discover_refs(url);
//     let head = refs
//         .iter()
//         .find(|(_, name)| name == "HEAD")
//         .map(|(h, _)| h.clone())
//         .expect("HEAD not found");
//
//     let pack = fetch_pack(url, &head);
//
//     unpack_pack(&pack, dir);
//
//     checkout_commit(dir, &head);
// }
//
// fn discover_refs(url: &str) -> Vec<(String, String)> {
//     let url = format!("{url}/info/refs?service=git-upload-pack");
//
//     let resp = reqwest::blocking::get(url).unwrap().bytes().unwrap();
//
//     parse_pkt_refs(&resp)
// }
//
// fn fetch_pack(url: &str, head: &str) -> Vec<u8> {
//     let url = format!("{url}/git-upload-pack");
//
//     let body = format!(
//         "0032want {} side-band-64k thin-pack ofs-delta\n00000009done\n",
//         head
//     );
//
//     let client = Client::new();
//
//     client
//         .post(url)
//         .header("Content-Type", "application/x-git-upload-pack-request")
//         .body(body)
//         .send()
//         .unwrap()
//         .bytes()
//         .unwrap()
//         .to_vec()
// }
//
// fn parse_pkt_refs(data: &[u8]) -> Vec<(String, String)> {
//     let mut refs = Vec::new();
//     let mut pos = 0;
//
//     while pos + 4 <= data.len() {
//         let len =
//             usize::from_str_radix(std::str::from_utf8(&data[pos..pos + 4]).unwrap(), 16).unwrap();
//
//         if len == 0 {
//             pos += 4;
//             continue;
//         }
//
//         let line = &data[pos + 4..pos + len];
//         let text = std::str::from_utf8(line).unwrap().trim_end();
//
//         if text.contains("# service=") {
//             pos += len;
//             continue;
//         }
//
//         if text.len() > 40 {
//             let hash = &text[..40];
//             let name = text[41..].split('\0').next().unwrap();
//
//             refs.push((hash.to_string(), name.to_string()));
//         }
//
//         pos += len;
//     }
//
//     refs
// }
//
// fn find_pack(data: &[u8]) -> usize {
//     data.windows(4)
//         .position(|w| w == b"PACK")
//         .expect("PACK header not found")
// }
//
// fn unpack_pack(data: &[u8], repo: &str) {
//     let start = find_pack(data);
//
//     let mut cursor = Cursor::new(&data[start..]);
//
//     let mut header = [0u8; 4];
//     cursor.read_exact(&mut header).unwrap();
//
//     let _version = read_u32(&mut cursor);
//     let count = read_u32(&mut cursor);
//
//     for _ in 0..count {
//         unpack_object(&mut cursor, repo);
//     }
// }
//
// fn read_u32<R: Read>(r: &mut R) -> u32 {
//     let mut buf = [0u8; 4];
//     r.read_exact(&mut buf).unwrap();
//     u32::from_be_bytes(buf)
// }
//
// fn unpack_object<R: Read>(cursor: &mut R, repo: &str) {
//     let mut first = [0u8; 1];
//     cursor.read_exact(&mut first).unwrap();
//
//     let obj_type = (first[0] >> 4) & 7;
//
//     let mut shift = 4;
//     let mut size = (first[0] & 0xf) as usize;
//
//     if first[0] & 0x80 != 0 {
//         loop {
//             let mut b = [0u8; 1];
//             cursor.read_exact(&mut b).unwrap();
//
//             size |= ((b[0] & 0x7f) as usize) << shift;
//             shift += 7;
//
//             if b[0] & 0x80 == 0 {
//                 break;
//             }
//         }
//     }
//
//     let mut decoder = ZlibDecoder::new(cursor);
//
//     let mut data = Vec::new();
//     decoder.read_to_end(&mut data).unwrap();
//
//     let kind = match obj_type {
//         1 => "commit",
//         2 => "tree",
//         3 => "blob",
//         _ => panic!("unsupported object"),
//     };
//
//     let header = format!("{kind} {}\0", data.len());
//
//     let mut store = header.into_bytes();
//     store.extend(data);
//
//     let hash = hex::encode(Sha1::digest(&store));
//
//     let (d, f) = hash.split_at(2);
//
//     let obj_dir = format!("{repo}/.git/objects/{d}");
//     fs::create_dir_all(&obj_dir).unwrap();
//
//     let path = format!("{obj_dir}/{f}");
//
//     let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
//
//     encoder.write_all(&store).unwrap();
//
//     fs::write(path, encoder.finish().unwrap()).unwrap();
// }
//
// fn checkout_commit(repo: &str, commit: &str) {
//     let obj = read_object_from_repo(repo, commit);
//
//     let text = String::from_utf8_lossy(&obj);
//
//     let tree = text.lines().find(|l| l.starts_with("tree ")).unwrap()[5..].to_string();
//
//     checkout_tree(repo, &tree, Path::new(repo));
// }
//
// fn checkout_tree(repo: &str, tree: &str, base: &Path) {
//     let obj = read_object_from_repo(repo, tree);
//
//     let null = obj.iter().position(|&b| b == 0).unwrap();
//
//     let mut data = &obj[null + 1..];
//
//     while !data.is_empty() {
//         let space = data.iter().position(|&b| b == b' ').unwrap();
//
//         let mode = std::str::from_utf8(&data[..space]).unwrap();
//
//         let rest = &data[space + 1..];
//
//         let null = rest.iter().position(|&b| b == 0).unwrap();
//
//         let name = std::str::from_utf8(&rest[..null]).unwrap();
//
//         let sha = hex::encode(&rest[null + 1..null + 21]);
//
//         let path = base.join(name);
//
//         if mode == "40000" {
//             fs::create_dir_all(&path).unwrap();
//             checkout_tree(repo, &sha, &path);
//         } else {
//             let blob = read_object_from_repo(repo, &sha);
//
//             let null = blob.iter().position(|&b| b == 0).unwrap();
//
//             fs::write(&path, &blob[null + 1..]).unwrap();
//         }
//
//         data = &rest[null + 21..];
//     }
// }
//
// fn read_object_from_repo(repo: &str, hash: &str) -> Vec<u8> {
//     let (d, f) = hash.split_at(2);
//
//     let path = format!("{repo}/.git/objects/{d}/{f}");
//
//     let compressed = fs::read(path).unwrap();
//
//     let mut decoder = ZlibDecoder::new(&compressed[..]);
//
//     let mut buf = Vec::new();
//
//     decoder.read_to_end(&mut buf).unwrap();
//
//     buf
// }
