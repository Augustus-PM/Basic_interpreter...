use crate::ast::{Ast, AstNode, BinaryOp, UnaryOp};
pub struct Interpreter {}

impl Interpreter {
    pub fn new() -> Self {
        Interpreter {}
    }

    pub fn visit(&mut self, node: &AstNode) -> i32 {
        match node {
            AstNode::Integer(value) => *value,
            AstNode::UnaryOp(op, node) => {
                let value = self.visit(node);
                match op {
                    UnaryOp::Plus => value,
                    UnaryOp::Minus => -value,
        }
            },
            AstNode::BinaryOp(op, left, right) => {
                let left_value = self.visit(left);
                let right_value = self.visit(right);
                match op {
                    BinaryOp::Plus => left_value + right_value,
                    BinaryOp::Minus => left_value - right_value,
                    BinaryOp::Mul => left_value * right_value,
                    BinaryOp::Div => left_value / right_value,
    }
            },
        }
    }

    pub fn interpret(&mut self, ast: &Ast) -> i32 {
        self.visit(&ast.root)
    }
}

