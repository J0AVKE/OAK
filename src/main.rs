use::std::collections::HashMap;
mod lexer;
mod parser;
use lexer::lexer;
use parser::{ Parser, Expr };

use crate::{lexer::Token, parser::Variable};

pub fn eval(expr: &Expr, env: &HashMap<String, usize>) -> usize {
    match expr {
        Expr::Number(n) => return *n,
        Expr::Binary {
            left, operand, right 
            } => {
                let left_val = eval(left, &env);
                let right_val = eval(right, &env);
                match operand {
                    Token::PLUS => left_val + right_val,
                    Token::MINUS => left_val - right_val,
                    _ => panic!("This is unknown operand used")
                }
            },
        Expr::Variable(str) => *env.get(str).expect("This variable {str} does not exist"),
    }
}

fn eval_statement(binary: Variable, env: &mut HashMap<String, usize>) {
    let result = eval(&binary.value, env);
    env.insert(binary.name, result);
}

fn main() {
    let mut env = HashMap::new();
    let tokens = lexer("var y = 20; var x = y + 30;").unwrap();
    let mut parser = Parser::new(tokens);
    println!("{:#?}", parser.current());
    let exprs = parser.parse();
    for expr in exprs {
        eval_statement(expr, &mut env);
    };
    // let binary = exprs[0].clone();

    println!("Result: {:#?}", env);
}