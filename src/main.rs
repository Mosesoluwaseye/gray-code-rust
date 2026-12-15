use std::io::{self, Read};

use gray_code_rust::generate_gray_code;

fn main() {
    let mut input = String::new();

    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read input");

    let n: usize = input
        .trim()
        .parse()
        .expect("Invalid input");

    let gray_codes = generate_gray_code(n);

    for code in gray_codes {
        println!("{code}");
    }
}