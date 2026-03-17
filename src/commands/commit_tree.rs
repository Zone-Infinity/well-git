use crate::utils::object::store_object;

pub fn commit_tree(args: &[String]) -> String {
    if args.len() < 3 {
        panic!("Usage: commit-tree <tree_sha> [-p <parent_sha>] -m <message>");
    }

    let tree = &args[0];

    let mut parent: Option<&String> = None;
    let mut message: Option<&String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-p" => {
                parent = Some(&args[i + 1]);
                i += 2;
            }
            "-m" => {
                message = Some(&args[i + 1]);
                i += 2;
            }
            _ => i += 1,
        }
    }

    let message = message.expect("commit message required");

    let author = "John Doe <john@example.com> 1234567890 +0000";

    let mut body = String::new();

    body.push_str(&format!("tree {}\n", tree));

    if let Some(parent_sha) = parent {
        body.push_str(&format!("parent {}\n", parent_sha));
    }

    body.push_str(&format!("author {}\n", author));
    body.push_str(&format!("committer {}\n", author));
    body.push('\n');
    body.push_str(message);
    body.push('\n');

    let header = format!("commit {}\0", body.len());

    let mut object = header.into_bytes();
    object.extend(body.as_bytes());

    let hash = store_object(&object);

    hash
}
