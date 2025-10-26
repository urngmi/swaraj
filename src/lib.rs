pub mod token;
pub mod lexer;
pub mod ast;
pub mod parser;
pub mod value;
pub mod interpreter;
pub mod error;

use error::SwarajError;
use lexer::Lexer;
use parser::Parser;
use interpreter::Interpreter;

pub fn run(source: String) -> Result<(), SwarajError> {
    // Lexical analysis
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize().map_err(|e| SwarajError::LexError(e))?;

    // Parsing
    let mut parser = Parser::new(tokens);
    let program = parser.parse()?;

    // Interpretation
    let mut interpreter = Interpreter::new();
    interpreter.interpret(&program)?;

    Ok(())
}
