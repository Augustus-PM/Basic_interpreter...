use crate::ast::{Ast, AstNode, BinaryOp, UnaryOp};
use crate::lexer::{Lexer, Token, TokenType};

pub struct Parser<'a> {
    lexer: Lexer<'a>,
    current_token: Token,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Result<Self, String> {
        let mut lexer = Lexer::new(input);
        let current_token = lexer.next_token()?;
        Ok(Parser {
            lexer,
            current_token,
        })
    }

    fn unexpected(&self) -> String {
        match self.current_token.token_type {
            TokenType::EOF => "Unexpected end of input".to_string(),
            _ => format!("Unexpected token: {}", self.current_token.value),
        }
    }

    fn eat(&mut self, token_type: TokenType) -> Result<(), String> {
        if self.current_token.token_type == token_type {
            self.current_token = self.lexer.next_token()?;
            Ok(())
        } else {
            Err(self.unexpected())
        }
    }

    fn factor(&mut self) -> Result<AstNode, String> {
        let token = self.current_token.clone();
        match token.token_type {
            TokenType::Integer => {
                self.eat(TokenType::Integer)?;
                token
                    .value
                    .parse()
                    .map(AstNode::Integer)
                    .map_err(|_| format!("Integer out of range: {}", token.value))
            }
            TokenType::Identifier => {
                self.eat(TokenType::Identifier)?;
                Ok(AstNode::Variable(token.value))
            }
            TokenType::Plus => {
                self.eat(TokenType::Plus)?;
                Ok(AstNode::UnaryOp(UnaryOp::Plus, Box::new(self.factor()?)))
            }
            TokenType::Minus => {
                self.eat(TokenType::Minus)?;
                Ok(AstNode::UnaryOp(UnaryOp::Minus, Box::new(self.factor()?)))
            }
            TokenType::LParen => {
                self.eat(TokenType::LParen)?;
                let node = self.expr()?;
                self.eat(TokenType::RParen)?;
                Ok(node)
            }
            _ => Err(self.unexpected()),
        }
    }

    fn term(&mut self) -> Result<AstNode, String> {
        let mut node = self.factor()?;

        loop {
            let token = self.current_token.clone();
            match token.token_type {
                TokenType::Mul => {
                    self.eat(TokenType::Mul)?;
                    node =
                        AstNode::BinaryOp(BinaryOp::Mul, Box::new(node), Box::new(self.factor()?));
                }
                TokenType::Div => {
                    self.eat(TokenType::Div)?;
                    node =
                        AstNode::BinaryOp(BinaryOp::Div, Box::new(node), Box::new(self.factor()?));
                }
                _ => break,
            }
        }

        Ok(node)
    }

    fn expr(&mut self) -> Result<AstNode, String> {
        let mut node = self.term()?;

        loop {
            let token = self.current_token.clone();
            match token.token_type {
                TokenType::Plus => {
                    self.eat(TokenType::Plus)?;
                    node =
                        AstNode::BinaryOp(BinaryOp::Plus, Box::new(node), Box::new(self.term()?));
                }
                TokenType::Minus => {
                    self.eat(TokenType::Minus)?;
                    node =
                        AstNode::BinaryOp(BinaryOp::Minus, Box::new(node), Box::new(self.term()?));
                }
                _ => break,
            }
        }

        Ok(node)
    }

    fn statement(&mut self) -> Result<AstNode, String> {
        let starts_with_identifier = self.current_token.token_type == TokenType::Identifier;
        let node = self.expr()?;

        if self.current_token.token_type != TokenType::Assign {
            return Ok(node);
        }
        match node {
            AstNode::Variable(name) if starts_with_identifier => {
                self.eat(TokenType::Assign)?;
                Ok(AstNode::Assign(name, Box::new(self.statement()?)))
            }
            _ => Err("Invalid assignment target".to_string()),
        }
    }

    pub fn parse(&mut self) -> Result<Ast, String> {
        let node = self.statement()?;
        self.eat(TokenType::EOF)?;
        Ok(Ast::new(node))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let mut parser = Parser::new("5+5").unwrap();
        let ast = parser.parse().unwrap();
        println!("{:?}", ast);
    }
}
