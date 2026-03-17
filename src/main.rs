mod commands;
mod utils;

use commands::{
    cat_file::cat_file, hash_object::hash_object, init::init, ls_tree::ls_tree,
    write_tree::write_tree,
};
use std::env;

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
