#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    Integer,
    Plus,
    Minus,
    Mul,
    Div,
    LParen,
    RParen,
    EOF,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub value: String,
}

impl Token {
    pub fn new(token_type: TokenType, value: String) -> Self {
        Token { token_type, value }
    }
}

// Lexer

pub struct Lexer<'a> {
    input: &'a str,
    position: usize,
    current_char: Option<char>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut lexer = Lexer {
            input,
            position: 0,
            current_char: None,
        };
        lexer.current_char = lexer.input.chars().nth(lexer.position);
        lexer
    }

    fn advance(&mut self) {
        self.position += 1;
        self.current_char = self.input.chars().nth(self.position);
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current_char {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn integer(&mut self) -> String {
        let mut result = String::new();
        while let Some(ch) = self.current_char {
            if ch.is_digit(10) {
                result.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        result
    }

    pub fn next_token(&mut self) -> Token {
        while let Some(ch) = self.current_char {
            if ch.is_whitespace() {
                self.skip_whitespace();
                continue;
            }

            if ch.is_digit(10) {
                return Token::new(TokenType::Integer, self.integer());
    }

            match ch {
            '+' => {
                self.advance();
                    return Token::new(TokenType::Plus, "+".to_string());
                },
            '-' => {
                self.advance();
                    return Token::new(TokenType::Minus, "-".to_string());
                },
            '*' => {
                self.advance();
                    return Token::new(TokenType::Mul, "*".to_string());
                },
            '/' => {
                self.advance();
                    return Token::new(TokenType::Div, "/".to_string());
                },
            '(' => {
                self.advance();
                    return Token::new(TokenType::LParen, "(".to_string());
                },
            ')' => {
                self.advance();
                    return Token::new(TokenType::RParen, ")".to_string());
                },
                _ => panic!("Unexpected character: {}", ch),
        }
    }

        Token::new(TokenType::EOF, "".to_string())
    }
}
