#![allow(unused_variables)]
use std::env;
use std::fs;

#[derive(Debug, PartialEq, Clone)]
struct Token {
    token_type: String,
    lexeme: String,
    literal: String,
}

impl Token {
    fn from_byte(input: &u8) -> Self {
        match input {
            b'(' => Token {
                token_type: "LEFT_PAREN".to_string(),
                lexeme: "(".to_string(),
                literal: "null".to_string(),
            },
            b')' => Token {
                token_type: "RIGHT_PAREN".to_string(),
                lexeme: ")".to_string(),
                literal: "null".to_string(),
            },
            b'{' => Token {
                token_type: "LEFT_BRACE".to_string(),
                lexeme: "{".to_string(),
                literal: "null".to_string(),
            },
            b'}' => Token {
                token_type: "RIGHT_BRACE".to_string(),
                lexeme: "}".to_string(),
                literal: "null".to_string(),
            },
            _ => Token {
                token_type: "ILLEGAL".to_string(),
                lexeme: "".to_string(),
                literal: "null".to_string(),
            },
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
struct Scanner {
    tokens: Vec<Token>,
}

impl Scanner {
    fn new(input: &str) -> Self {
        let mut tokens: Vec<Token> = Vec::new();
        let mut characters = input.as_bytes().into_iter();

        while let Some(ch) = characters.next() {
            // handle multi-characters string
            // if ch.is_ascii_alphabetic() || *ch == b'_' {}

            // handle multi-characters numbers
            // if ch.is_ascii_digit() {}

            // handle whitespace
            if ch.is_ascii_whitespace() {
                continue;
            }

            // eof
            // if *ch == 0 {}

            let token = Token::from_byte(ch);
            tokens.push(token);
        }

        tokens.push(Token {
            token_type: "EOF".to_string(),
            lexeme: "".to_string(),
            literal: "null".to_string(),
        });

        Scanner { tokens }
    }

    fn print(self) {
        for token in self.tokens {
            println!("{} {} {}", token.token_type, token.lexeme, token.literal);
        }
    }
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

            let scanner = Scanner::new(&file_contents);
            scanner.print();
        }
        _ => {
            eprintln!("Unknown command: {}", command);
        }
    }
}
