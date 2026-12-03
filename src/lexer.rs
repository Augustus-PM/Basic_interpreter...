use std::str::Chars;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    Integer,
    Identifier,
    Plus,
    Minus,
    Mul,
    Div,
    Assign,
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
    chars: Chars<'a>,
    current_char: Option<char>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut chars = input.chars();
        let current_char = chars.next();
        Lexer {
            chars,
            current_char,
        }
    }

    fn advance(&mut self) {
        self.current_char = self.chars.next();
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

    fn take_while(&mut self, predicate: fn(char) -> bool) -> String {
        let mut result = String::new();
        while let Some(ch) = self.current_char {
            if predicate(ch) {
                result.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        result
    }

    pub fn next_token(&mut self) -> Result<Token, String> {
        self.skip_whitespace();

        let ch = match self.current_char {
            Some(ch) => ch,
            None => return Ok(Token::new(TokenType::EOF, String::new())),
        };

        if ch.is_ascii_digit() {
            let value = self.take_while(|c| c.is_ascii_digit());
            return Ok(Token::new(TokenType::Integer, value));
        }

        if ch.is_alphabetic() || ch == '_' {
            let value = self.take_while(|c| c.is_alphanumeric() || c == '_');
            return Ok(Token::new(TokenType::Identifier, value));
        }

        let token_type = match ch {
            '+' => TokenType::Plus,
            '-' => TokenType::Minus,
            '*' => TokenType::Mul,
            '/' => TokenType::Div,
            '=' => TokenType::Assign,
            '(' => TokenType::LParen,
            ')' => TokenType::RParen,
            _ => return Err(format!("Unexpected character: {}", ch)),
        };
        self.advance();
        Ok(Token::new(token_type, ch.to_string()))
    }
}
