    use::std::collections::HashMap;
mod lexer;
mod parser;
use lexer::lexer;
use parser::{ Parser, Expr, Value };

use crate::{lexer::Token, parser::{Statement}};

pub fn eval(expr: &Expr, env: &mut HashMap<String, Value>) -> Value {
    match expr {
        Expr::Number(n) => return Value::Number(*n),
        Expr::Binary {
            left, operand, right 
            } => {
                let left_val = eval(left, env);
                let right_val = eval(right, env);

                let l_val = match left_val {
                    Value::Number(l) => l,
                    Value::Boolean(_) => panic!("Not the expected expression")
                };
                let r_val = match right_val{
                    Value::Number(r) => r,
                    Value::Boolean(_) => panic!("Not the expected expression")
                };
                match operand {
                    Token::PLUS => Value::Number(l_val + r_val),
                    Token::MINUS => Value::Number(l_val - r_val),
                    _ => panic!("This is unknown operand used")
                }
            },
        Expr::Variable(str) => env.get(str).expect("This variable {str} does not exist").clone(),
        Expr::Boolean(bool) => return Value::Boolean(*bool),
        Expr::Comparison {
            left, operand, right 
            } => {
                let left_val = eval(left, env);
                let right_val = eval(right, env);

                let l_val = match left_val {
                    Value::Number(l) => l,
                    Value::Boolean(bool) => {
                        if bool {
                            let num: usize = 1;
                            num
                        }
                        else{
                            let num: usize = 0;
                            num
                        }
                    }
                };
                let r_val = match right_val{
                    Value::Number(r) => r,
                    Value::Boolean(bool) => {
                        if bool {
                            let num: usize = 1;
                            num
                        }
                        else{
                            let num: usize = 0;
                            num
                        }
                    }
                };
                match operand {
                    Token::GT => Value::Boolean(l_val > r_val),
                    Token::LT => Value::Boolean(l_val < r_val),
                    Token::EQ => Value::Boolean(l_val == r_val),
                    _ => panic!("This is unknown operand used")
                }
            },
            Expr::Assign { target, value } => {
                let new_val = eval(value, env);
                env.insert(target.to_string().clone(), new_val.clone());
                new_val
            }
    }
}

fn eval_statement(binary: Statement, env: &mut HashMap<String, Value>) {
    match binary {
        Statement::VarDecl(binary) => {
            let result = eval(&binary.value, env);
            env.insert(binary.name, result);
        },
        Statement::If { condition, body } => {
            let condiitions = eval(&condition,  env);
            if condiitions == Value::Boolean(true) {
                for stmt in body {
                    eval_statement(stmt , env);
                }
            }
        },
        Statement::While { condition, body } => {
            let mut conditions = eval(&condition, env);

            while conditions == Value::Boolean(true) {
                for stmt in body.iter().clone() {
                    eval_statement(stmt.clone(), env);

                    conditions = eval(&condition, env);
                }
            }
        },
        Statement::Block(stmts) => {
            for stmt in stmts {
                eval_statement(stmt, env);
            }
        },
        Statement::Expression(expr) => {
            eval(&expr, env);
        }
    }
}

fn main() {
    let mut env = HashMap::new();
    // for (var x = 0; x < 3; x + 1) { var y = x + 1; }
    let tokens = lexer("for (var x = 0; x < 3; x = x + 1) { var y = x + 1; }").unwrap();
    let mut parser = Parser::new(tokens);
    println!("{:#?}", parser.current());
    let exprs = parser.parse();
    // For all the Variable (struct) where we need the value (Expr (enum)) in the vector.
    for expr in exprs {
        eval_statement(expr, &mut env);
    };

    println!("Result: {:#?}", env);
}