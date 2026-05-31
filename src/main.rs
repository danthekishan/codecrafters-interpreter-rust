#![allow(unused_variables)]
use std::collections::VecDeque;
use std::env;
use std::fs;
use std::process::exit;
use std::slice::Iter;

#[derive(Debug, PartialEq, Clone)]
struct Token {
    line_number: i16,
    token_type: String,
    lexeme: String,
    literal: String,
}

impl Token {
    fn new(line_number: i16, token_type: &str, lexeme: &str, literal: &str) -> Self {
        Token {
            line_number,
            token_type: token_type.to_string(),
            lexeme: lexeme.to_string(),
            literal: literal.to_string(),
        }
    }
}

#[derive(Debug, Clone)]
struct Characters<'a> {
    characters: Iter<'a, u8>,
    pending: VecDeque<u8>,
}

impl<'a> Characters<'a> {
    fn new(input: &'a str) -> Self {
        Characters {
            characters: input.as_bytes().iter(),
            pending: VecDeque::new(),
        }
    }

    fn peek(&mut self) -> Option<u8> {
        if let Some(item) = self.next() {
            self.pending.push_back(item);
            Some(item)
        } else {
            None
        }
    }
}

impl<'a> Iterator for Characters<'a> {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        if !self.pending.is_empty() {
            self.pending.pop_front()
        } else {
            self.characters.next().copied()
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
        let mut characters = Characters::new(input);

        while let Some(ch) = characters.next() {
            // handle multi-characters string
            // if ch.is_ascii_alphabetic() || *ch == b'_' {}

            // handle multi-characters numbers
            // if ch.is_ascii_digit() {}

            // handle whitespace
            if ch.is_ascii_whitespace() {
                if ch == b'\n' {
                    line_count += 1;
                }
                continue;
            }

            let token = match ch {
                b'(' => Token::new(line_count, "LEFT_PAREN", "(", "null"),
                b')' => Token::new(line_count, "RIGHT_PAREN", ")", "null"),
                b'{' => Token::new(line_count, "LEFT_BRACE", "{", "null"),
                b'}' => Token::new(line_count, "RIGHT_BRACE", "}", "null"),
                b'*' => Token::new(line_count, "STAR", "*", "null"),
                b'.' => Token::new(line_count, "DOT", ".", "null"),
                b',' => Token::new(line_count, "COMMA", ",", "null"),
                b'+' => Token::new(line_count, "PLUS", "+", "null"),
                b'-' => Token::new(line_count, "MINUS", "-", "null"),
                b';' => Token::new(line_count, "SEMICOLON", ";", "null"),
                b'=' => {
                    if let Some(next_char) = characters.peek()
                        && next_char == b'='
                    {
                        characters.next();
                        Token::new(line_count, "EQUAL_EQUAL", "==", "null")
                    } else {
                        Token::new(line_count, "EQUAL", "=", "null")
                    }
                }
                b'!' => {
                    if let Some(next_char) = characters.peek()
                        && next_char == b'='
                    {
                        characters.next();
                        Token::new(line_count, "BANG_EQUAL", "!=", "null")
                    } else {
                        Token::new(line_count, "BANG", "!", "null")
                    }
                }
                b'<' => {
                    if let Some(next_char) = characters.peek()
                        && next_char == b'='
                    {
                        characters.next();
                        Token::new(line_count, "LESS_EQUAL", "<=", "null")
                    } else {
                        Token::new(line_count, "LESS", "<", "null")
                    }
                }
                b'>' => {
                    if let Some(next_char) = characters.peek()
                        && next_char == b'='
                    {
                        characters.next();
                        Token::new(line_count, "GREATER_EQUAL", ">=", "null")
                    } else {
                        Token::new(line_count, "GREATER", ">", "null")
                    }
                }
                b'/' => {
                    if let Some(next_char) = characters.peek()
                        && next_char == b'/'
                    {
                        // comments are ignored
                        while let Some(next) = characters.next()
                            && next != b'\n'
                        {
                            continue;
                        }
                        // increate the line count
                        line_count += 1;
                        continue;
                    } else {
                        Token::new(line_count, "SLASH", "/", "null")
                    }
                }
                b'"' => {
                    let mut string_value = String::new();
                    let mut token = Token::new(line_count, "UNTERMINATED_STRING", "", "null");

                    for next in characters.by_ref() {
                        if next == b'\n' {
                            line_count += 1;
                            token = Token::new(line_count - 1, "UNTERMINATED_STRING", "", "null");
                            break;
                        } else if next == b'"' {
                            token = Token::new(
                                line_count,
                                "STRING",
                                format!("\"{}\"", string_value).as_str(),
                                string_value.as_str(),
                            );
                            break;
                        } else {
                            // accumulate string
                            string_value.push(next as char);
                        }
                    }

                    token
                }
                _ => {
                    let mut buffer = [0; 4];
                    Token::new(
                        line_count,
                        "ILLEGAL",
                        "",
                        (ch as char).encode_utf8(&mut buffer),
                    )
                }
            };

            if token.token_type == "ILLEGAL" {
                errors.push(format!(
                    "[line {}] Error: Unexpected character: {}",
                    token.line_number, token.literal
                ));
            } else if token.token_type == "UNTERMINATED_STRING" {
                errors.push(format!(
                    "[line {}] Error: Unterminated string.",
                    token.line_number
                ));
            } else {
                tokens.push(token);
            }
        }

        tokens.push(Token {
            line_number: line_count,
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
