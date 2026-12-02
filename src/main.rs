mod lexer;
use lexer::{ lexer, Token };

fn main() {
    assert_eq!(lexer("42").unwrap(), vec![(Token::NUMBER, "42".to_string())]);
    assert_eq!(lexer("foo").unwrap(), vec![(Token::IDENTIFIER, "foo".to_string())]);
    assert_eq!(lexer("x1").unwrap(), vec![(Token::IDENTIFIER, "x1".to_string())]);
}
