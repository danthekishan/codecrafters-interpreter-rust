#![allow(unused_variables)]
use std::env;
use std::fs;
use std::process::exit;

#[derive(Debug, PartialEq, Clone)]
struct Token {
    token_type: String,
    lexeme: String,
    literal: String,
}

impl Token {
    fn new(token_type: &str, lexeme: &str, literal: &str) -> Self {
        Token {
            token_type: token_type.to_string(),
            lexeme: lexeme.to_string(),
            literal: literal.to_string(),
        }
    }

    fn from_byte(input: &u8) -> Self {
        match input {
            b'(' => Token::new("LEFT_PAREN", "(", "null"),
            b')' => Token::new("RIGHT_PAREN", ")", "null"),
            b'{' => Token::new("LEFT_BRACE", "{", "null"),
            b'}' => Token::new("RIGHT_BRACE", "}", "null"),
            b'*' => Token::new("STAR", "*", "null"),
            b'.' => Token::new("DOT", ".", "null"),
            b',' => Token::new("COMMA", ",", "null"),
            b'+' => Token::new("PLUS", "+", "null"),
            b'-' => Token::new("MINUS", "-", "null"),
            b';' => Token::new("SEMICOLON", ";", "null"),
            b'/' => Token::new("SLASH", "/", "null"),
            _ => {
                let mut buffer = [0; 4];
                Token::new("ILLEGAL", "", (*input as char).encode_utf8(&mut buffer))
            }
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
struct Scanner {
    tokens: Vec<Token>,
    errors: Vec<String>,
}

impl Scanner {
    fn new(input: &str) -> Self {
        let mut line_count: i16 = 1;
        let mut tokens: Vec<Token> = Vec::new();
        let mut errors: Vec<String> = Vec::new();
        let mut characters = input.as_bytes().into_iter();

        while let Some(ch) = characters.next() {
            // handle multi-characters string
            // if ch.is_ascii_alphabetic() || *ch == b'_' {}

            // handle multi-characters numbers
            // if ch.is_ascii_digit() {}

            // handle whitespace
            if ch.is_ascii_whitespace() {
                if *ch == b'\n' {
                    line_count += 1;
                }
                continue;
            }

            // eof
            // if *ch == 0 {}

            let token = Token::from_byte(ch);
            if token.token_type == "ILLEGAL" {
                errors.push(format!(
                    "[Line {}] Error: Unexpected character: {}",
                    line_count, token.literal
                ));
            } else {
                tokens.push(token);
            }
        }

        tokens.push(Token {
            token_type: "EOF".to_string(),
            lexeme: "".to_string(),
            literal: "null".to_string(),
        });

        Scanner { tokens, errors }
    }

    fn print(self) {
        let errors_exists = self.errors.len();
        for error in self.errors {
            eprintln!("{error}");
        }

        for token in self.tokens {
            println!("{} {} {}", token.token_type, token.lexeme, token.literal);
        }

        if errors_exists > 0 {
            exit(65);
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
