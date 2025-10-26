use crate::ast::*;
use crate::error::SwarajError;
use crate::token::Token;

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, position: 0 }
    }

    fn current_token(&self) -> &Token {
        self.tokens.get(self.position).unwrap_or(&Token::Eof)
    }

    fn peek_token(&self) -> &Token {
        self.tokens.get(self.position + 1).unwrap_or(&Token::Eof)
    }

    fn advance(&mut self) {
        if self.position < self.tokens.len() {
            self.position += 1;
        }
    }

    fn expect(&mut self, expected: Token) -> Result<(), SwarajError> {
        if std::mem::discriminant(self.current_token()) == std::mem::discriminant(&expected) {
            self.advance();
            Ok(())
        } else {
            Err(SwarajError::ParseError(format!(
                "Expected {:?}, found {:?}",
                expected,
                self.current_token()
            )))
        }
    }

    pub fn parse(&mut self) -> Result<Program, SwarajError> {
        let mut statements = Vec::new();
        while *self.current_token() != Token::Eof {
            statements.push(self.parse_statement()?);
        }
        Ok(Program { statements })
    }

    fn parse_statement(&mut self) -> Result<Stmt, SwarajError> {
        match self.current_token() {
            Token::Samajh => self.parse_var_decl(),
            Token::Kaarya => self.parse_func_decl(),
            Token::Jar => self.parse_if(),
            Token::Prati => self.parse_for(),
            Token::Paryant => self.parse_while(),
            Token::Dya => self.parse_return(),
            Token::Bol => self.parse_print(),
            Token::Identifier(_) => {
                // Could be assignment or expression
                if matches!(self.peek_token(), Token::Equal) {
                    self.parse_assignment()
                } else {
                    self.parse_expr_stmt()
                }
            }
            _ => self.parse_expr_stmt(),
        }
    }

    fn parse_var_decl(&mut self) -> Result<Stmt, SwarajError> {
        self.advance(); // Skip 'samajh'
        
        let name = match self.current_token() {
            Token::Identifier(s) => s.clone(),
            _ => {
                return Err(SwarajError::ParseError(
                    "Expected identifier after variable declaration".to_string(),
                ))
            }
        };
        self.advance();

        // Optional type annotation
        let type_annotation = if matches!(self.current_token(), Token::Colon) {
            self.advance();
            Some(self.parse_type()?)
        } else {
            None
        };

        self.expect(Token::Equal)?;
        let value = self.parse_expr()?;

        Ok(Stmt::VarDecl {
            name,
            type_annotation,
            value,
        })
    }

    fn parse_type(&mut self) -> Result<Type, SwarajError> {
        let ty = match self.current_token() {
            Token::Puranaank => Type::Puranaank,
            Token::Ardhaank => Type::Ardhaank,
            Token::Akshar => Type::Akshar,
            Token::Satya | Token::Asatya => Type::Bool,
            Token::Yaadi => {
                self.advance();
                self.expect(Token::Less)?;
                let inner = self.parse_type()?;
                self.expect(Token::Greater)?;
                return Ok(Type::Yaadi(Box::new(inner)));
            }
            _ => {
                return Err(SwarajError::ParseError(format!(
                    "Expected type, found {:?}",
                    self.current_token()
                )))
            }
        };
        self.advance();
        Ok(ty)
    }

    fn parse_func_decl(&mut self) -> Result<Stmt, SwarajError> {
        self.advance(); // Skip 'kaarya'

        let name = match self.current_token() {
            Token::Identifier(s) => s.clone(),
            _ => {
                return Err(SwarajError::ParseError(
                    "Expected function name".to_string(),
                ))
            }
        };
        self.advance();

        self.expect(Token::LeftParen)?;
        let params = self.parse_params()?;
        self.expect(Token::RightParen)?;

        // Optional return type
        let return_type = if matches!(self.current_token(), Token::Colon) {
            self.advance();
            Some(self.parse_type()?)
        } else {
            None
        };

        self.expect(Token::LeftBrace)?;
        let body = self.parse_block()?;
        self.expect(Token::RightBrace)?;

        Ok(Stmt::FuncDecl {
            name,
            params,
            return_type,
            body,
        })
    }

    fn parse_params(&mut self) -> Result<Vec<(String, Type)>, SwarajError> {
        let mut params = Vec::new();

        if matches!(self.current_token(), Token::RightParen) {
            return Ok(params);
        }

        loop {
            let name = match self.current_token() {
                Token::Identifier(s) => s.clone(),
                _ => break,
            };
            self.advance();

            self.expect(Token::Colon)?;
            let ty = self.parse_type()?;

            params.push((name, ty));

            if !matches!(self.current_token(), Token::Comma) {
                break;
            }
            self.advance(); // Skip comma
        }

        Ok(params)
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>, SwarajError> {
        let mut stmts = Vec::new();
        while !matches!(self.current_token(), Token::RightBrace | Token::Eof) {
            stmts.push(self.parse_statement()?);
        }
        Ok(stmts)
    }

    fn parse_if(&mut self) -> Result<Stmt, SwarajError> {
        self.advance(); // Skip 'jar'
        self.expect(Token::LeftParen)?;
        let condition = self.parse_expr()?;
        self.expect(Token::RightParen)?;

        // Optional 'tar' (then)
        if matches!(self.current_token(), Token::Tar) {
            self.advance();
        }

        self.expect(Token::LeftBrace)?;
        let then_block = self.parse_block()?;
        self.expect(Token::RightBrace)?;

        let else_block = if matches!(self.current_token(), Token::Naahi) {
            self.advance();
            // Optional 'tar' after 'naahi'
            if matches!(self.current_token(), Token::Tar) {
                self.advance();
            }
            self.expect(Token::LeftBrace)?;
            let block = self.parse_block()?;
            self.expect(Token::RightBrace)?;
            Some(block)
        } else {
            None
        };

        Ok(Stmt::If {
            condition,
            then_block,
            else_block,
        })
    }

    fn parse_for(&mut self) -> Result<Stmt, SwarajError> {
        self.advance(); // Skip 'prati'

        let var = match self.current_token() {
            Token::Identifier(s) => s.clone(),
            _ => {
                return Err(SwarajError::ParseError(
                    "Expected iterator variable".to_string(),
                ))
            }
        };
        self.advance();

        // Syntax: prati i madhye 0..10 { ... }
        self.expect(Token::Madhye)?; // 'madhye'
        let start = self.parse_expr()?;
        
        if !matches!(self.current_token(), Token::DotDot) {
            return Err(SwarajError::ParseError(
                "Expected '..' in range expression".to_string(),
            ));
        }
        self.advance(); // skip '..'
        
        let end = self.parse_expr()?;
        
        self.expect(Token::LeftBrace)?;
        let body = self.parse_block()?;
        self.expect(Token::RightBrace)?;
        
        Ok(Stmt::For {
            var,
            start,
            end,
            body,
        })
    }

    fn parse_while(&mut self) -> Result<Stmt, SwarajError> {
        self.advance(); // Skip 'paryant'
        self.expect(Token::LeftParen)?;
        let condition = self.parse_expr()?;
        self.expect(Token::RightParen)?;

        self.expect(Token::LeftBrace)?;
        let body = self.parse_block()?;
        self.expect(Token::RightBrace)?;

        Ok(Stmt::While { condition, body })
    }

    fn parse_return(&mut self) -> Result<Stmt, SwarajError> {
        self.advance(); // Skip 'dya'

        let value = if matches!(
            self.current_token(),
            Token::Newline | Token::Semicolon | Token::RightBrace | Token::Eof
        ) {
            None
        } else {
            Some(self.parse_expr()?)
        };

        Ok(Stmt::Return(value))
    }

    fn parse_print(&mut self) -> Result<Stmt, SwarajError> {
        self.advance(); // Skip 'bol'
        
        // Support both `bol(expr)` and `bol expr` syntax
        let expr = if matches!(self.current_token(), Token::LeftParen) {
            self.advance();
            let e = self.parse_expr()?;
            self.expect(Token::RightParen)?;
            e
        } else {
            self.parse_expr()?
        };
        
        Ok(Stmt::Print(expr))
    }

    fn parse_assignment(&mut self) -> Result<Stmt, SwarajError> {
        let name = match self.current_token() {
            Token::Identifier(s) => s.clone(),
            _ => {
                return Err(SwarajError::ParseError(
                    "Expected identifier in assignment".to_string(),
                ))
            }
        };
        self.advance();
        self.expect(Token::Equal)?;
        let value = self.parse_expr()?;

        Ok(Stmt::Assignment { name, value })
    }

    fn parse_expr_stmt(&mut self) -> Result<Stmt, SwarajError> {
        let expr = self.parse_expr()?;
        Ok(Stmt::ExprStmt(expr))
    }

    fn parse_expr(&mut self) -> Result<Expr, SwarajError> {
        self.parse_or_expr()
    }

    fn parse_or_expr(&mut self) -> Result<Expr, SwarajError> {
        let mut left = self.parse_and_expr()?;

        while matches!(self.current_token(), Token::Kiva) {
            self.advance();
            let right = self.parse_and_expr()?;
            left = Expr::Binary {
                left: Box::new(left),
                op: BinaryOp::Or,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_and_expr(&mut self) -> Result<Expr, SwarajError> {
        let mut left = self.parse_equality_expr()?;

        while matches!(self.current_token(), Token::Aani) {
            self.advance();
            let right = self.parse_equality_expr()?;
            left = Expr::Binary {
                left: Box::new(left),
                op: BinaryOp::And,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_equality_expr(&mut self) -> Result<Expr, SwarajError> {
        let mut left = self.parse_comparison_expr()?;

        while matches!(
            self.current_token(),
            Token::EqualEqual | Token::NotEqual
        ) {
            let op = match self.current_token() {
                Token::EqualEqual => BinaryOp::Equal,
                Token::NotEqual => BinaryOp::NotEqual,
                _ => unreachable!(),
            };
            self.advance();
            let right = self.parse_comparison_expr()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_comparison_expr(&mut self) -> Result<Expr, SwarajError> {
        let mut left = self.parse_additive_expr()?;

        while matches!(
            self.current_token(),
            Token::Less | Token::Greater | Token::LessEqual | Token::GreaterEqual
        ) {
            let op = match self.current_token() {
                Token::Less => BinaryOp::Less,
                Token::Greater => BinaryOp::Greater,
                Token::LessEqual => BinaryOp::LessEqual,
                Token::GreaterEqual => BinaryOp::GreaterEqual,
                _ => unreachable!(),
            };
            self.advance();
            let right = self.parse_additive_expr()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_additive_expr(&mut self) -> Result<Expr, SwarajError> {
        let mut left = self.parse_multiplicative_expr()?;

        while matches!(self.current_token(), Token::Plus | Token::Minus) {
            let op = match self.current_token() {
                Token::Plus => BinaryOp::Add,
                Token::Minus => BinaryOp::Sub,
                _ => unreachable!(),
            };
            self.advance();
            let right = self.parse_multiplicative_expr()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_multiplicative_expr(&mut self) -> Result<Expr, SwarajError> {
        let mut left = self.parse_postfix_expr()?;

        while matches!(self.current_token(), Token::Star | Token::Slash) {
            let op = match self.current_token() {
                Token::Star => BinaryOp::Mul,
                Token::Slash => BinaryOp::Div,
                _ => unreachable!(),
            };
            self.advance();
            let right = self.parse_postfix_expr()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_postfix_expr(&mut self) -> Result<Expr, SwarajError> {
        let mut expr = self.parse_primary_expr()?;

        loop {
            match self.current_token() {
                Token::LeftParen => {
                    self.advance();
                    let args = self.parse_args()?;
                    self.expect(Token::RightParen)?;
                    
                    let name = match expr {
                        Expr::Identifier(ref n) => n.clone(),
                        _ => {
                            return Err(SwarajError::ParseError(
                                "Expected function name before ()".to_string(),
                            ))
                        }
                    };
                    
                    expr = Expr::Call { name, args };
                }
                Token::LeftBracket => {
                    self.advance();
                    let index = self.parse_expr()?;
                    self.expect(Token::RightBracket)?;
                    expr = Expr::Index {
                        object: Box::new(expr),
                        index: Box::new(index),
                    };
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    fn parse_args(&mut self) -> Result<Vec<Expr>, SwarajError> {
        let mut args = Vec::new();

        if matches!(self.current_token(), Token::RightParen) {
            return Ok(args);
        }

        args.push(self.parse_expr()?);

        while matches!(self.current_token(), Token::Comma) {
            self.advance();
            args.push(self.parse_expr()?);
        }

        Ok(args)
    }

    fn parse_primary_expr(&mut self) -> Result<Expr, SwarajError> {
        match self.current_token() {
            Token::Integer(n) => {
                let val = *n;
                self.advance();
                Ok(Expr::Integer(val))
            }
            Token::Float(f) => {
                let val = *f;
                self.advance();
                Ok(Expr::Float(val))
            }
            Token::String(s) => {
                let val = s.clone();
                self.advance();
                Ok(Expr::String(val))
            }
            Token::Satya | Token::True => {
                self.advance();
                Ok(Expr::Bool(true))
            }
            Token::Asatya | Token::False => {
                self.advance();
                Ok(Expr::Bool(false))
            }
            Token::Identifier(s) => {
                let name = s.clone();
                self.advance();
                Ok(Expr::Identifier(name))
            }
            Token::LeftParen => {
                self.advance();
                let expr = self.parse_expr()?;
                self.expect(Token::RightParen)?;
                Ok(expr)
            }
            Token::LeftBracket => {
                self.advance();
                let elements = self.parse_list_elements()?;
                self.expect(Token::RightBracket)?;
                Ok(Expr::List(elements))
            }
            _ => Err(SwarajError::ParseError(format!(
                "Unexpected token: {:?}",
                self.current_token()
            ))),
        }
    }

    fn parse_list_elements(&mut self) -> Result<Vec<Expr>, SwarajError> {
        let mut elements = Vec::new();

        if matches!(self.current_token(), Token::RightBracket) {
            return Ok(elements);
        }

        elements.push(self.parse_expr()?);

        while matches!(self.current_token(), Token::Comma) {
            self.advance();
            if matches!(self.current_token(), Token::RightBracket) {
                break; // Trailing comma
            }
            elements.push(self.parse_expr()?);
        }

        Ok(elements)
    }
}
