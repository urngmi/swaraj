use crate::ast::*;
use crate::value::Value;
use std::collections::HashMap;
use std::fmt;

#[derive(Debug)]
pub struct RuntimeError {
    pub message: String,
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Runtime error: {}", self.message)
    }
}

impl std::error::Error for RuntimeError {}

impl From<String> for RuntimeError {
    fn from(message: String) -> Self {
        RuntimeError { message }
    }
}

pub struct Interpreter {
    globals: HashMap<String, Value>,
    locals: Vec<HashMap<String, Value>>,
    return_value: Option<Value>,
}

impl Interpreter {
    pub fn new() -> Self {
        Interpreter {
            globals: HashMap::new(),
            locals: Vec::new(),
            return_value: None,
        }
    }

    pub fn interpret(&mut self, program: &Program) -> Result<(), RuntimeError> {
        for stmt in &program.statements {
            self.execute_statement(stmt)?;
            if self.return_value.is_some() {
                break;
            }
        }
        Ok(())
    }

    fn execute_statement(&mut self, stmt: &Stmt) -> Result<(), RuntimeError> {
        match stmt {
            Stmt::VarDecl {
                name,
                type_annotation: _,
                value,
            } => {
                let val = self.evaluate_expression(value)?;
                self.set_variable(name.clone(), val);
                Ok(())
            }
            Stmt::FuncDecl {
                name,
                params,
                return_type: _,
                body,
            } => {
                let param_names = params.iter().map(|(n, _)| n.clone()).collect();
                let func = Value::Function {
                    params: param_names,
                    body: body.clone(),
                };
                self.globals.insert(name.clone(), func);
                Ok(())
            }
            Stmt::If {
                condition,
                then_block,
                else_block,
            } => {
                let cond_value = self.evaluate_expression(condition)?;
                if cond_value.is_truthy() {
                    for stmt in then_block {
                        self.execute_statement(stmt)?;
                        if self.return_value.is_some() {
                            return Ok(());
                        }
                    }
                } else if let Some(else_stmts) = else_block {
                    for stmt in else_stmts {
                        self.execute_statement(stmt)?;
                        if self.return_value.is_some() {
                            return Ok(());
                        }
                    }
                }
                Ok(())
            }
            Stmt::For {
                var,
                start,
                end,
                body,
            } => {
                let start_val = self.evaluate_expression(start)?.to_integer()?;
                let end_val = self.evaluate_expression(end)?.to_integer()?;

                self.push_scope();
                for i in start_val..=end_val {
                    self.set_variable(var.clone(), Value::Integer(i));
                    for stmt in body {
                        self.execute_statement(stmt)?;
                        if self.return_value.is_some() {
                            self.pop_scope();
                            return Ok(());
                        }
                    }
                }
                self.pop_scope();
                Ok(())
            }
            Stmt::While { condition, body } => {
                loop {
                    let cond_value = self.evaluate_expression(condition)?;
                    if !cond_value.is_truthy() {
                        break;
                    }
                    for stmt in body {
                        self.execute_statement(stmt)?;
                        if self.return_value.is_some() {
                            return Ok(());
                        }
                    }
                }
                Ok(())
            }
            Stmt::Return(expr) => {
                let value = if let Some(e) = expr {
                    self.evaluate_expression(e)?
                } else {
                    Value::Void
                };
                self.return_value = Some(value);
                Ok(())
            }
            Stmt::Print(expr) => {
                let value = self.evaluate_expression(expr)?;
                println!("{}", value);
                Ok(())
            }
            Stmt::Assignment { name, value } => {
                let val = self.evaluate_expression(value)?;
                // Check if variable exists in any scope
                let mut found = false;
                for scope in self.locals.iter_mut().rev() {
                    if scope.contains_key(name) {
                        scope.insert(name.clone(), val.clone());
                        found = true;
                        break;
                    }
                }
                if !found && self.globals.contains_key(name) {
                    self.globals.insert(name.clone(), val);
                } else if !found {
                    // Variable doesn't exist, create it in current scope
                    self.set_variable(name.clone(), val);
                }
                Ok(())
            }
            Stmt::ExprStmt(expr) => {
                self.evaluate_expression(expr)?;
                Ok(())
            }
        }
    }

    fn evaluate_expression(&mut self, expr: &Expr) -> Result<Value, RuntimeError> {
        match expr {
            Expr::Integer(n) => Ok(Value::Integer(*n)),
            Expr::Float(f) => Ok(Value::Float(*f)),
            Expr::String(s) => Ok(Value::String(s.clone())),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::Identifier(name) => self.get_variable(name),
            Expr::Binary { left, op, right } => {
                let left_val = self.evaluate_expression(left)?;
                let right_val = self.evaluate_expression(right)?;
                self.evaluate_binary_op(&left_val, *op, &right_val)
            }
            Expr::Call { name, args } => self.call_function(name, args),
            Expr::List(elements) => {
                let mut values = Vec::new();
                for elem in elements {
                    values.push(self.evaluate_expression(elem)?);
                }
                Ok(Value::List(values))
            }
            Expr::Index { object, index } => {
                let obj = self.evaluate_expression(object)?;
                let idx = self.evaluate_expression(index)?;
                self.index_value(&obj, &idx)
            }
        }
    }

    fn evaluate_binary_op(
        &self,
        left: &Value,
        op: BinaryOp,
        right: &Value,
    ) -> Result<Value, RuntimeError> {
        match (left, right) {
            (Value::Integer(l), Value::Integer(r)) => match op {
                BinaryOp::Add => Ok(Value::Integer(l + r)),
                BinaryOp::Sub => Ok(Value::Integer(l - r)),
                BinaryOp::Mul => Ok(Value::Integer(l * r)),
                BinaryOp::Div => {
                    if *r == 0 {
                        Err(RuntimeError {
                            message: "Division by zero".to_string(),
                        })
                    } else {
                        Ok(Value::Integer(l / r))
                    }
                }
                BinaryOp::Equal => Ok(Value::Bool(l == r)),
                BinaryOp::NotEqual => Ok(Value::Bool(l != r)),
                BinaryOp::Less => Ok(Value::Bool(l < r)),
                BinaryOp::Greater => Ok(Value::Bool(l > r)),
                BinaryOp::LessEqual => Ok(Value::Bool(l <= r)),
                BinaryOp::GreaterEqual => Ok(Value::Bool(l >= r)),
                BinaryOp::And => Ok(Value::Bool(*l != 0 && *r != 0)),
                BinaryOp::Or => Ok(Value::Bool(*l != 0 || *r != 0)),
            },
            (Value::Float(l), Value::Float(r)) => match op {
                BinaryOp::Add => Ok(Value::Float(l + r)),
                BinaryOp::Sub => Ok(Value::Float(l - r)),
                BinaryOp::Mul => Ok(Value::Float(l * r)),
                BinaryOp::Div => Ok(Value::Float(l / r)),
                BinaryOp::Equal => Ok(Value::Bool((l - r).abs() < f64::EPSILON)),
                BinaryOp::NotEqual => Ok(Value::Bool((l - r).abs() >= f64::EPSILON)),
                BinaryOp::Less => Ok(Value::Bool(l < r)),
                BinaryOp::Greater => Ok(Value::Bool(l > r)),
                BinaryOp::LessEqual => Ok(Value::Bool(l <= r)),
                BinaryOp::GreaterEqual => Ok(Value::Bool(l >= r)),
                BinaryOp::And => Ok(Value::Bool(*l != 0.0 && *r != 0.0)),
                BinaryOp::Or => Ok(Value::Bool(*l != 0.0 || *r != 0.0)),
            },
            (Value::Integer(l), Value::Float(r)) => {
                let l = *l as f64;
                match op {
                    BinaryOp::Add => Ok(Value::Float(l + r)),
                    BinaryOp::Sub => Ok(Value::Float(l - r)),
                    BinaryOp::Mul => Ok(Value::Float(l * r)),
                    BinaryOp::Div => Ok(Value::Float(l / r)),
                    BinaryOp::Equal => Ok(Value::Bool((l - r).abs() < f64::EPSILON)),
                    BinaryOp::NotEqual => Ok(Value::Bool((l - r).abs() >= f64::EPSILON)),
                    BinaryOp::Less => Ok(Value::Bool(l < *r)),
                    BinaryOp::Greater => Ok(Value::Bool(l > *r)),
                    BinaryOp::LessEqual => Ok(Value::Bool(l <= *r)),
                    BinaryOp::GreaterEqual => Ok(Value::Bool(l >= *r)),
                    BinaryOp::And => Ok(Value::Bool(l != 0.0 && *r != 0.0)),
                    BinaryOp::Or => Ok(Value::Bool(l != 0.0 || *r != 0.0)),
                }
            }
            (Value::Float(l), Value::Integer(r)) => {
                let r = *r as f64;
                match op {
                    BinaryOp::Add => Ok(Value::Float(l + r)),
                    BinaryOp::Sub => Ok(Value::Float(l - r)),
                    BinaryOp::Mul => Ok(Value::Float(l * r)),
                    BinaryOp::Div => Ok(Value::Float(l / r)),
                    BinaryOp::Equal => Ok(Value::Bool((l - r).abs() < f64::EPSILON)),
                    BinaryOp::NotEqual => Ok(Value::Bool((l - r).abs() >= f64::EPSILON)),
                    BinaryOp::Less => Ok(Value::Bool(*l < r)),
                    BinaryOp::Greater => Ok(Value::Bool(*l > r)),
                    BinaryOp::LessEqual => Ok(Value::Bool(*l <= r)),
                    BinaryOp::GreaterEqual => Ok(Value::Bool(*l >= r)),
                    BinaryOp::And => Ok(Value::Bool(*l != 0.0 && r != 0.0)),
                    BinaryOp::Or => Ok(Value::Bool(*l != 0.0 || r != 0.0)),
                }
            }
            (Value::String(l), Value::String(r)) => match op {
                BinaryOp::Add => Ok(Value::String(format!("{}{}", l, r))),
                BinaryOp::Equal => Ok(Value::Bool(l == r)),
                BinaryOp::NotEqual => Ok(Value::Bool(l != r)),
                _ => Err(RuntimeError {
                    message: format!("Unsupported operation {:?} for strings", op),
                }),
            },
            (Value::Bool(l), Value::Bool(r)) => match op {
                BinaryOp::And => Ok(Value::Bool(*l && *r)),
                BinaryOp::Or => Ok(Value::Bool(*l || *r)),
                BinaryOp::Equal => Ok(Value::Bool(l == r)),
                BinaryOp::NotEqual => Ok(Value::Bool(l != r)),
                _ => Err(RuntimeError {
                    message: format!("Unsupported operation {:?} for booleans", op),
                }),
            },
            _ => Err(RuntimeError {
                message: format!("Type mismatch in binary operation: {:?}", op),
            }),
        }
    }

    fn call_function(&mut self, name: &str, args: &[Expr]) -> Result<Value, RuntimeError> {
        // Check for built-in functions first
        if name == "aikna" {
            return self.builtin_aikna(args);
        }
        
        let func = self.get_variable(name)?;

        match func {
            Value::Function { params, body } => {
                if args.len() != params.len() {
                    return Err(RuntimeError {
                        message: format!(
                            "Function '{}' expects {} arguments, got {}",
                            name,
                            params.len(),
                            args.len()
                        ),
                    });
                }

                let mut arg_values = Vec::new();
                for arg in args {
                    arg_values.push(self.evaluate_expression(arg)?);
                }

                self.push_scope();
                for (param, value) in params.iter().zip(arg_values.iter()) {
                    self.set_variable(param.clone(), value.clone());
                }

                for stmt in &body {
                    self.execute_statement(stmt)?;
                    if let Some(ret_val) = self.return_value.take() {
                        self.pop_scope();
                        return Ok(ret_val);
                    }
                }

                self.pop_scope();
                Ok(Value::Void)
            }
            _ => Err(RuntimeError {
                message: format!("'{}' is not a function", name),
            }),
        }
    }

    fn index_value(&self, object: &Value, index: &Value) -> Result<Value, RuntimeError> {
        match (object, index) {
            (Value::List(items), Value::Integer(idx)) => {
                let idx = *idx as usize;
                items.get(idx).cloned().ok_or_else(|| RuntimeError {
                    message: format!("Index {} out of bounds", idx),
                })
            }
            (Value::Map(map), Value::String(key)) => {
                map.get(key).cloned().ok_or_else(|| RuntimeError {
                    message: format!("Key '{}' not found in map", key),
                })
            }
            _ => Err(RuntimeError {
                message: "Invalid indexing operation".to_string(),
            }),
        }
    }

    fn push_scope(&mut self) {
        self.locals.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.locals.pop();
    }

    fn set_variable(&mut self, name: String, value: Value) {
        if let Some(scope) = self.locals.last_mut() {
            scope.insert(name, value);
        } else {
            self.globals.insert(name, value);
        }
    }

    fn get_variable(&self, name: &str) -> Result<Value, RuntimeError> {
        for scope in self.locals.iter().rev() {
            if let Some(value) = scope.get(name) {
                return Ok(value.clone());
            }
        }
        
        self.globals.get(name).cloned().ok_or_else(|| RuntimeError {
            message: format!("Undefined variable: '{}'", name),
        })
    }
    
    fn builtin_aikna(&mut self, args: &[Expr]) -> Result<Value, RuntimeError> {
        // aikna() - reads input from stdin
        // Returns the input as a string
        // Optional: aikna() with no args reads a line
        //          aikna("prompt") displays prompt then reads
        
        use std::io::{self, Write};
        
        // Display prompt if provided
        if !args.is_empty() {
            let prompt = self.evaluate_expression(&args[0])?;
            if let Value::String(s) = prompt {
                print!("{}", s);
                io::stdout().flush().unwrap();
            }
        }
        
        // Read input
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .map_err(|e| RuntimeError {
                message: format!("Failed to read input: {}", e),
            })?;
        
        // Trim newline and return as string
        let input = input.trim().to_string();
        
        // Try to parse as integer, otherwise return as string
        if let Ok(n) = input.parse::<i64>() {
            Ok(Value::Integer(n))
        } else if let Ok(f) = input.parse::<f64>() {
            Ok(Value::Float(f))
        } else {
            Ok(Value::String(input))
        }
    }
}
