use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Puranaank,  // integer
    Ardhaank,   // float
    Akshar,     // string (अक्षर - text/characters)
    Bool,       // boolean
    Yaadi(Box<Type>),  // list/array
    Nakasha(Box<Type>, Box<Type>),  // map/dictionary
    Void,
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Type::Puranaank => write!(f, "puranaank"),
            Type::Ardhaank => write!(f, "ardhaank"),
            Type::Akshar => write!(f, "akshar"),
            Type::Bool => write!(f, "bool"),
            Type::Yaadi(inner) => write!(f, "yaadi<{}>", inner),
            Type::Nakasha(k, v) => write!(f, "nakasha<{},{}>", k, v),
            Type::Void => write!(f, "void"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Integer(i64),
    Float(f64),
    String(String),
    Bool(bool),
    Identifier(String),
    Binary {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
    },
    Call {
        name: String,
        args: Vec<Expr>,
    },
    List(Vec<Expr>),
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Equal,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    VarDecl {
        name: String,
        type_annotation: Option<Type>,
        value: Expr,
    },
    FuncDecl {
        name: String,
        params: Vec<(String, Type)>,
        return_type: Option<Type>,
        body: Vec<Stmt>,
    },
    If {
        condition: Expr,
        then_block: Vec<Stmt>,
        else_block: Option<Vec<Stmt>>,
    },
    For {
        var: String,
        start: Expr,
        end: Expr,
        body: Vec<Stmt>,
    },
    While {
        condition: Expr,
        body: Vec<Stmt>,
    },
    Return(Option<Expr>),
    Print(Expr),
    Assignment {
        name: String,
        value: Expr,
    },
    ExprStmt(Expr),
}

#[derive(Debug, Clone)]
pub struct Program {
    pub statements: Vec<Stmt>,
}
