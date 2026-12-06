mod lexer;
mod parser;
use lexer::{ lexer };

fn main() {
    println!("{:?}", lexer("var x = 10;"));
}
