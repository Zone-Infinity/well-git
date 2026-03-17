use crate::utils::object::read_object;

pub fn cat_file(args: &[String]) {
    if args.len() < 2 || args[0] != "-p" {
        println!("Usage: cat-file -p <hash>");
        return;
    }

    let object = read_object(&args[1]);
    let null_pos = object.iter().position(|&b| b == 0).unwrap();
    let content = &object[null_pos + 1..];

    print!("{}", String::from_utf8_lossy(content));
}
