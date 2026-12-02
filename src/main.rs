mod parser;
mod analyzer;

use std::fs;

fn main() {
    let contents = fs::read_to_string("./test.txt").unwrap();

    let messages: Vec<parser::Message> =
        parser::parse_messages(&contents);

    println!("{:#?}", messages);

}
