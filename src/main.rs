mod lexer;
mod parser;
use lexer::lexer;
use parser::Parser;

fn main() {
    let tokens = lexer("var x=10; var y = 20;").unwrap();
    let mut parser = Parser::new(tokens);
    println!("{}", parser.current());
    println!("The values : {:#?}", parser.parse());
}
