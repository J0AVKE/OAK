mod lexer;
mod parser;
use lexer::lexer;
use parser::{ Parser, Expr };

use crate::lexer::Token;

pub fn eval(expr: &Expr) -> usize {
    match expr {
        Expr::Number(n) => return *n,
        Expr::Binary {
            left, operand, right 
            } => {
                let left_val = eval(left);
                let right_val = eval(right);
                match operand {
                    Token::PLUS => left_val + right_val,
                    Token::MINUS => left_val - right_val,
                    _ => panic!("This is unknown operand used")
                }
            },
        Expr::Variable(str) => {
            match str {
                _ => panic!("Undefined")
            }
        }
    }
}

fn main() {
    let tokens = lexer("var y = 20; var x = y + 30;").unwrap();
    let mut parser = Parser::new(tokens);
    println!("{:#?}", parser.current());
    let expr = parser.parse();
    let binary = expr[0].clone();

    let binary_value = binary.value.clone();
    println!("Result: {:#?}", eval(&binary_value));
}