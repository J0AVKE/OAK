use crate::lexer::Token;

#[derive(Debug)]
struct Parser {
    current_value: usize,
    tokens: Vec<Token>,
    current_token: Option<Token>
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        let first_item = tokens.first().cloned();

        Self {
            current_value: 0,
            tokens: tokens,
            current_token: first_item
        }
    }
    fn current(&self) {
        let _ = format!("{:?} is the current token type", self.current_token);
    }
    fn advance(&mut self) {
        if self.current_value+1 < self.tokens.len() {
            self.current_value += 1;
            self.current_token = Some(self.tokens[self.current_value].clone());
        }
        else {
            self.current_token = None;
        }
    }
}

// pub fn expect(dtype: Token, dtype2: &Token) {
//     if dtype2 != dtype {
//         return println!("Not the expected type here");
//     }
// }

// pub fn parseVarDecl(tokens: Vec<Token>) {
//     expect(Token::VAR, &tokens[0]);
// }