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

    fn next_if(&mut self, condition: impl Fn(u8) -> bool) -> Option<u8> {
        match self.next() {
            Some(item) => {
                if condition(item) {
                    Some(item)
                } else {
                    self.pending.push_back(item);
                    None
                }
            }
            None => None,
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

#[derive(Debug, Clone)]
struct Scanner<'a> {
    line_count: i16,
    characters: Characters<'a>,
    tokens: Vec<Token>,
    errors: Vec<String>,
}

impl<'a> Scanner<'a> {
    fn new(input: &'a str) -> Self {
        Scanner {
            line_count: 1,
            tokens: Vec::new(),
            errors: Vec::new(),
            characters: Characters::new(input),
        }
    }

    fn match_single_token(&mut self, ch: u8) -> Token {
        match ch {
            b'(' => Token::new(self.line_count, "LEFT_PAREN", "(", "null"),
            b')' => Token::new(self.line_count, "RIGHT_PAREN", ")", "null"),
            b'{' => Token::new(self.line_count, "LEFT_BRACE", "{", "null"),
            b'}' => Token::new(self.line_count, "RIGHT_BRACE", "}", "null"),
            b'*' => Token::new(self.line_count, "STAR", "*", "null"),
            b'.' => Token::new(self.line_count, "DOT", ".", "null"),
            b',' => Token::new(self.line_count, "COMMA", ",", "null"),
            b'+' => Token::new(self.line_count, "PLUS", "+", "null"),
            b'-' => Token::new(self.line_count, "MINUS", "-", "null"),
            b';' => Token::new(self.line_count, "SEMICOLON", ";", "null"),
            b'=' => {
                if let Some(next_char) = self.characters.peek()
                    && next_char == b'='
                {
                    self.characters.next();
                    Token::new(self.line_count, "EQUAL_EQUAL", "==", "null")
                } else {
                    Token::new(self.line_count, "EQUAL", "=", "null")
                }
            }
            b'!' => {
                if let Some(next_char) = self.characters.peek()
                    && next_char == b'='
                {
                    self.characters.next();
                    Token::new(self.line_count, "BANG_EQUAL", "!=", "null")
                } else {
                    Token::new(self.line_count, "BANG", "!", "null")
                }
            }
            b'<' => {
                if let Some(next_char) = self.characters.peek()
                    && next_char == b'='
                {
                    self.characters.next();
                    Token::new(self.line_count, "LESS_EQUAL", "<=", "null")
                } else {
                    Token::new(self.line_count, "LESS", "<", "null")
                }
            }
            b'>' => {
                if let Some(next_char) = self.characters.peek()
                    && next_char == b'='
                {
                    self.characters.next();
                    Token::new(self.line_count, "GREATER_EQUAL", ">=", "null")
                } else {
                    Token::new(self.line_count, "GREATER", ">", "null")
                }
            }
            b'/' => {
                if let Some(next_char) = self.characters.peek()
                    && next_char == b'/'
                {
                    // comments are ignored
                    while let Some(next) = self.characters.next()
                        && next != b'\n'
                    {
                        continue;
                    }
                    // increate the line count
                    self.line_count += 1;
                    Token::new(self.line_count, "COMMENT", "null", "null")
                } else {
                    Token::new(self.line_count, "SLASH", "/", "null")
                }
            }
            b'"' => {
                let mut string_value = String::new();
                let mut token = Token::new(self.line_count, "UNTERMINATED_STRING", "", "null");

                for next in self.characters.by_ref() {
                    if next == b'\n' {
                        self.line_count += 1;
                        token = Token::new(self.line_count - 1, "UNTERMINATED_STRING", "", "null");
                        break;
                    } else if next == b'"' {
                        token = Token::new(
                            self.line_count,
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
                    self.line_count,
                    "ILLEGAL",
                    "",
                    (ch as char).encode_utf8(&mut buffer),
                )
            }
        }
    }

    fn match_namespace(&self, identifier: &str) -> Token {
        // and, class, else, false, for, fun, if, nil, or, print, return, super, this, true, var, while.

        match identifier {
            "and" => Token::new(self.line_count, "AND", identifier, "null"),
            "class" => Token::new(self.line_count, "CLASS", identifier, "null"),
            "else" => Token::new(self.line_count, "ELSE", identifier, "null"),
            "false" => Token::new(self.line_count, "FALSE", identifier, "null"),
            "for" => Token::new(self.line_count, "FOR", identifier, "null"),
            "fun" => Token::new(self.line_count, "FUN", identifier, "null"),
            "if" => Token::new(self.line_count, "IF", identifier, "null"),
            "nil" => Token::new(self.line_count, "NIL", identifier, "null"),
            "or" => Token::new(self.line_count, "OR", identifier, "null"),
            "print" => Token::new(self.line_count, "PRINT", identifier, "null"),
            "return" => Token::new(self.line_count, "RETURN", identifier, "null"),
            "super" => Token::new(self.line_count, "SUPER", identifier, "null"),
            "this" => Token::new(self.line_count, "THIS", identifier, "null"),
            "true" => Token::new(self.line_count, "TRUE", identifier, "null"),
            "var" => Token::new(self.line_count, "VAR", identifier, "null"),
            "while" => Token::new(self.line_count, "WHILE", identifier, "null"),
            _ => Token::new(self.line_count, "IDENTIFIER", identifier, "null"),
        }
    }

    fn scan(&mut self) {
        while let Some(ch) = self.characters.next() {
            let token: Option<Token>;
            // handle multi-characters string
            if ch.is_ascii_alphabetic() || ch == b'_' {
                let mut identifier = String::from(ch as char);

                while let Some(item) = self
                    .characters
                    .next_if(|item| item.is_ascii_alphanumeric() || item == b'_')
                {
                    identifier.push(item as char);
                }
                token = Some(self.match_namespace(&identifier));
            } else if ch.is_ascii_digit() {
                let mut integer = String::from(ch as char);
                let mut decimal = String::new();

                while let Some(item) = self.characters.next_if(|item| item.is_ascii_digit()) {
                    integer.push(item as char);
                }

                if let Some(item) = self.characters.peek()
                    && item == b'.'
                {
                    self.characters.next(); // yield the dot form iter
                    while let Some(item) = self.characters.next_if(|item| item.is_ascii_digit()) {
                        decimal.push(item as char);
                    }
                }

                let mut lexeme = integer.to_string();
                let mut literal = format!("{}.0", integer);

                if !decimal.is_empty() {
                    lexeme = format!("{}.{}", integer, decimal);
                }

                if !decimal.is_empty() && !decimal.starts_with("0") {
                    literal = lexeme.clone()
                }

                token = Some(Token::new(self.line_count, "NUMBER", &lexeme, &literal));
            } else if ch.is_ascii_whitespace() {
                if ch == b'\n' {
                    self.line_count += 1;
                }
                continue;
            } else {
                token = Some(self.match_single_token(ch));
            }

            if let Some(val) = token {
                if val.token_type == "ILLEGAL" {
                    self.errors.push(format!(
                        "[line {}] Error: Unexpected character: {}",
                        val.line_number, val.literal
                    ));
                } else if val.token_type == "UNTERMINATED_STRING" {
                    self.errors.push(format!(
                        "[line {}] Error: Unterminated string.",
                        val.line_number
                    ));
                } else if val.token_type == "COMMENT" {
                    continue;
                } else {
                    self.tokens.push(val);
                }
            }
        }

        self.tokens.push(Token {
            line_number: self.line_count,
            token_type: "EOF".to_string(),
            lexeme: "".to_string(),
            literal: "null".to_string(),
        });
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

            let mut scanner = Scanner::new(&file_contents);
            scanner.scan();
            scanner.print();
        }
        _ => {
            eprintln!("Unknown command: {}", command);
        }
    }
}
