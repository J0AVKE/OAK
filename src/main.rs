mod lexer;
mod parser;
use lexer::lexer;
use parser::Parser;

fn main() {
    let tokens = lexer("var x=10;").unwrap();
    let mut parser = Parser::new(tokens);
    println!("{}", parser.current());
    parser.advance();
    println!("{}", parser.current());
    println!("{}",parser.expect(lexer::Token::IDENTIFIER));
}
