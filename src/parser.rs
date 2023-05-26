use crate::ast::{Ast, AstNode, BinaryOp, UnaryOp};
use crate::lexer::{Lexer, Token, TokenType};

pub struct Parser<'a> {
    lexer: Lexer<'a>,
    current_token: Token,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut lexer = Lexer::new(input);
        let current_token = lexer.next_token();
        Parser { lexer, current_token }
    }

    fn eat(&mut self, token_type: TokenType) {
        if self.current_token.token_type == token_type {
            self.current_token = self.lexer.next_token();
        } else {
            panic!("Unexpected token type: {:?}", self.current_token.token_type);
        }
    }

    fn factor(&mut self) -> AstNode {
        let token = self.current_token.clone();
        match token.token_type {
            TokenType::Integer => {
                self.eat(TokenType::Integer);
                AstNode::Integer(token.value.parse().unwrap())
            },
            TokenType::Plus => {
                self.eat(TokenType::Plus);
                AstNode::UnaryOp(UnaryOp::Plus, Box::new(self.factor()))
            },
            TokenType::Minus => {
                self.eat(TokenType::Minus);
                AstNode::UnaryOp(UnaryOp::Minus, Box::new(self.factor()))
            },
            TokenType::LParen => {
                self.eat(TokenType::LParen);
                let node = self.expr();
                self.eat(TokenType::RParen);
                node
            },
            _ => panic!("Unexpected token type: {:?}", token.token_type),
        }
    }

    fn term(&mut self) -> AstNode {
        let mut node = self.factor();

        loop {
            let token = self.current_token.clone();
            match token.token_type {
                TokenType::Mul => {
                    self.eat(TokenType::Mul);
                    node = AstNode::BinaryOp(BinaryOp::Mul, Box::new(node), Box::new(self.factor()));
                },
                TokenType::Div => {
                    self.eat(TokenType::Div);
                    node = AstNode::BinaryOp(BinaryOp::Div, Box::new(node), Box::new(self.factor()));
                },
                _ => break,
            }
        }

        node
    }

    fn expr(&mut self) -> AstNode {
        let mut node = self.term();

        loop {
            let token = self.current_token.clone();
            match token.token_type {
                TokenType::Plus => {
                    self.eat(TokenType::Plus);
                    node = AstNode::BinaryOp(BinaryOp::Plus, Box::new(node), Box::new(self.term()));
                },
                TokenType::Minus => {
                    self.eat(TokenType::Minus);
                    node = AstNode::BinaryOp(BinaryOp::Minus, Box::new(node), Box::new(self.term()));
                },
                _ => break,
            }
        }

        node
    }

    pub fn parse(&mut self) -> Ast {
        let node = self.expr();
        Ast::new(node)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let mut parser = Parser::new("let a = 5 + 5; let b = 10; let c = a + b + 10; print(c);");
        let ast = parser.parse();
        println!("{:?}", ast);
    }
}
