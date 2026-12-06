use crate::lexer::Token;

pub fn expect(dtype: Token, dtype2: &Token) {
    if dtype2 != dtype {
        return println!("Not the expected type here");
    }
}

pub fn parseVarDecl(tokens: Vec<Token>) {
    expect(Token::VAR, &tokens[0]);
}