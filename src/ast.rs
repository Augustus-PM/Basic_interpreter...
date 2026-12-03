#[derive(Debug, Clone)]
pub enum AstNode {
    Integer(i32),
    Variable(String),
    Assign(String, Box<AstNode>),
    UnaryOp(UnaryOp, Box<AstNode>),
    BinaryOp(BinaryOp, Box<AstNode>, Box<AstNode>),
}

#[derive(Debug, Clone)]
pub enum UnaryOp {
    Plus,
    Minus,
}

#[derive(Debug, Clone)]
pub enum BinaryOp {
    Plus,
    Minus,
    Mul,
    Div,
}

#[derive(Debug, Clone)]
pub struct Ast {
    pub root: AstNode,
}

impl Ast {
    pub fn new(root: AstNode) -> Self {
        Ast { root }
    }
}
