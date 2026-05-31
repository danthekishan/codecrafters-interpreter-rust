#![allow(unused_variables)]
use std::env;
use std::fs;

#[derive(Debug, PartialEq, Clone)]
enum Tokens {
    Var,
    Identifier,
    String,
    Eof,
}

fn scanner(file_content: &str) {
    let mut characters = file_content.as_bytes().into_iter();

    while let Some(ch) = characters.next() {
        // handle multi-characters string
        // if ch.is_ascii_alphabetic() || *ch == b'_' {}

        // handle multi-characters numbers
        // if ch.is_ascii_digit() {}

        // handle whitespace
        // if ch.is_ascii_whitespace() {}

        // eof
        // if *ch == 0 {}

        // match ch {
        //
        // }
    }

    println!("EOF  null");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} tokenize <filename>", args[0]);
        return;
    }

    let command = &args[1];
    let filename = &args[2];

    match command.as_str() {
        "tokenize" => {
            // You can use print statements as follows for debugging, they'll be visible when running tests.
            eprintln!("Logs from your program will appear here!");

            let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
                eprintln!("Failed to read file {}", filename);
                String::new()
            });

            if !file_contents.is_empty() {
                scanner(&file_contents);
            } else {
                println!("EOF  null");
            }
        }
        _ => {
            eprintln!("Unknown command: {}", command);
        }
    }
}
