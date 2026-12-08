use crate::{lexer::Token};

#[derive(Debug, Clone)]
pub enum Expr {
    Number(usize),
    Binary{
        left: Box<Expr>,
        operand: Token,
        right: Box<Expr>
    }
}

#[derive(Debug, Clone)]
pub struct Variable {
    pub name: String,
    pub value: Expr
}

#[derive(Debug)]
pub struct Parser<'a> {
    current_value: usize,
    tokens: Vec<(&'a str, Token)>,
    current_token: Option<(&'a str, Token)>
}

impl<'a> Parser<'a> {
    pub fn new(tokens: Vec<(&'a str, Token)>) -> Self {
        let first_item = tokens.first().cloned();

        Self {
            current_value: 0,
            tokens: tokens,
            current_token: first_item
        }
    }

    pub fn current(&self) -> Token {
        self.current_token.as_ref().unwrap().1.clone()
    }

    pub fn advance(&mut self) {
        if self.current_value+1 < self.tokens.len() {
            self.current_value += 1;
            self.current_token = Some(self.tokens[self.current_value].clone());
        }
        else {
            self.current_token = None;
        }
    }

    fn check(&self, dtype: &Token) -> bool {
        return self.current_token.as_ref().unwrap().1 == *dtype
    }

    pub fn expect(&mut self, dtype: Token) -> &str {
        if !self.check(&dtype) {
            panic!("Expected {:?}, found {:?}", dtype, self.current_token.as_ref().unwrap().1);
        }
        let value = self.current_token.as_ref().unwrap().0;
        self.advance();
        value
    }

    pub fn parse_expr(&mut self) -> Expr {
        let value: usize = self.expect(Token::NUMBER).parse().unwrap();
        let operand = self.current();
        if operand == Token::PLUS || operand == Token::MINUS {
            self.advance();
            let binary = Expr::Binary{
                left: Box::new(Expr::Number(value)),
                operand: operand,
                right: Box::new(self.parse_expr())
            };
            binary
        }
        else {
            let number = Expr::Number(value);
            return number;
        }

    }
    pub fn parse_var_decl(&mut self) -> Variable {
        self.expect(Token::VAR);
        let name = self.expect(Token::IDENTIFIER).to_string();
        self.expect(Token::ASSIGN);
        let value = self.parse_expr();
        let var = Variable{
            name: name,
            value: value
        };
        var
    }
    
    pub fn parse_statement(&mut self) -> Variable {
        let decl = self.parse_var_decl();
        self.expect(Token::SEMICOLON);
        decl
    }
    
    pub fn parse(&mut self) -> Vec<Variable> {
        let mut statements = Vec::new();
        while !self.check(&Token::EOF) {
            let stmt = self.parse_statement();
            statements.push(stmt);
        }
        self.expect(Token::EOF);
        statements
    }
}

