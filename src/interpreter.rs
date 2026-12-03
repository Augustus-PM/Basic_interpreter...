use crate::ast::{Ast, AstNode, BinaryOp, UnaryOp};
use std::collections::HashMap;

pub struct Interpreter {
    variables: HashMap<String, i32>,
}

impl Interpreter {
    pub fn new() -> Self {
        Interpreter {
            variables: HashMap::new(),
        }
    }

    pub fn visit(&mut self, node: &AstNode) -> Result<i32, String> {
        match node {
            AstNode::Integer(value) => Ok(*value),
            AstNode::Variable(name) => self
                .variables
                .get(name)
                .copied()
                .ok_or_else(|| format!("Undefined variable: {}", name)),
            AstNode::Assign(name, node) => {
                let value = self.visit(node)?;
                self.variables.insert(name.clone(), value);
                Ok(value)
            }
            AstNode::UnaryOp(op, node) => {
                let value = self.visit(node)?;
                match op {
                    UnaryOp::Plus => Ok(value),
                    UnaryOp::Minus => value.checked_neg().ok_or_else(overflow),
                }
            }
            AstNode::BinaryOp(op, left, right) => {
                let left_value = self.visit(left)?;
                let right_value = self.visit(right)?;
                match op {
                    BinaryOp::Plus => left_value.checked_add(right_value),
                    BinaryOp::Minus => left_value.checked_sub(right_value),
                    BinaryOp::Mul => left_value.checked_mul(right_value),
                    BinaryOp::Div => {
                        if right_value == 0 {
                            return Err("Division by zero".to_string());
                        }
                        left_value.checked_div(right_value)
                    }
                }
                .ok_or_else(overflow)
            }
        }
    }

    pub fn interpret(&mut self, ast: &Ast) -> Result<i32, String> {
        self.visit(&ast.root)
    }
}

fn overflow() -> String {
    "Integer overflow".to_string()
}
