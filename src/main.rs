mod commands;
mod utils;

use commands::*;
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
        "commit-tree" => println!("{}", commit_tree(&args[2..])),
        cmd => println!("unknown command: {}", cmd),
    }
}
