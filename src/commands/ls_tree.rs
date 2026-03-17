use crate::utils::object::read_object;

pub fn ls_tree(args: &[String]) {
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
