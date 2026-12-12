use std::vec;

use crate::lexer::Token::{self, ASSIGN, SEMICOLON};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(usize),
    Boolean(bool)
}

#[derive(Debug, Clone)]
pub enum Expr {
    Number(usize),
    Binary{
        left: Box<Expr>,
        operand: Token,
        right: Box<Expr>
    },
    Variable(String),
    Boolean(bool),
    Comparison{
        left: Box<Expr>,
        operand: Token,
        right: Box<Expr>
    },
    Assign{
        target: String,
        value: Box<Expr>
    }
}

#[derive(Debug, Clone)]
pub struct Variable {
    pub name: String,
    pub value: Expr
}

#[derive(Debug, Clone)]
pub enum Statement {
    VarDecl(Variable),
    If {
        condition: Expr,
        body: Vec<Statement>
    },
    While {
        condition: Expr,
        body: Vec<Statement>
    },
    Block(Vec<Statement>),
    Expression(Expr)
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

    // this checks for the current token
    pub fn current(&self) -> Token {
        self.current_token.as_ref().unwrap().1.clone()
    }

    // Moves the pointer to the current token
    pub fn advance(&mut self) {
        if self.current_value+1 < self.tokens.len() {
            self.current_value += 1;
            self.current_token = Some(self.tokens[self.current_value].clone());
        }
        else {
            self.current_token = None;
        }
    }

    // This checks for if the current token is the expected token
    fn check(&self, dtype: &Token) -> bool {
        return self.current_token.as_ref().unwrap().1 == *dtype
    }

    // This uses the check method to validate the token
    pub fn expect(&mut self, dtype: Token) -> &str {
        if !self.check(&dtype) {
            panic!("Expected {:?}, found {:?}", dtype, self.current_token.as_ref().unwrap().1);
        }
        let value = self.current_token.as_ref().unwrap().0;
        self.advance();
        value
    }

    // This is the parser for my expressions
    pub fn parse_expr(&mut self) -> Expr {
        if self.check(&Token::IDENTIFIER) {
            let target = self.expect(Token::IDENTIFIER).to_string();
            let assign = matches!(self.current_token.as_ref(), Some((_, Token::ASSIGN)));
            if assign {
                self.expect(Token::ASSIGN);
                let value = self.parse_expr();
                Expr::Assign { target: target.to_string(), value: Box::new(value) }
            }
            else {
                let number = Expr::Variable(target.to_string());
                let operand = self.current();
                if operand == Token::PLUS || operand == Token::MINUS {
                    self.advance();
                    let binary = Expr::Binary{
                        left: Box::new(number),
                        operand: operand,
                        right: Box::new(self.parse_expr())
                    };
                    return binary;
                }
                else if operand == Token::LT || operand == Token::GT || operand == Token::EQ {
                    self.advance();
                    let binary = Expr::Comparison{
                        left: Box::new(number),
                        operand: operand,
                        right: Box::new(self.parse_expr())
                    };
                    return binary;
                }
                Expr::Variable(target.to_string())
            }
        }
        else if self.check(&Token::NUMBER) {
            let value: usize = self.expect(Token::NUMBER).parse().unwrap();
            let number = Expr::Number(value);
            let operand = self.current();
            if operand == Token::PLUS || operand == Token::MINUS {
                self.advance();
                let binary = Expr::Binary{
                    left: Box::new(number),
                    operand: operand,
                    right: Box::new(self.parse_expr())
                };
                return binary;
            }
            else if operand == Token::LT || operand == Token::GT || operand == Token::EQ {
                self.advance();
                let binary = Expr::Comparison{
                    left: Box::new(number),
                    operand: operand,
                    right: Box::new(self.parse_expr())
                };
                return binary;
            }
            else {
                return number;
            }
        }
        else if self.check(&Token::TRUE) {
            let boolean = Expr::Boolean(true);
            let operand = self.current();
            self.advance();
            if operand == Token::EQ {
                let binary = Expr::Comparison{
                    left: Box::new(boolean),
                    operand: operand,
                    right: Box::new(self.parse_expr())
                };
                return binary;
            }
            else {
                Expr::Boolean(true)
            }
        }
        else if self.check(&Token::FALSE) {
            let boolean = Expr::Boolean(false);
            let operand = self.current();
            self.advance();
            if operand == Token::EQ {
                let binary = Expr::Comparison{
                    left: Box::new(boolean),
                    operand: operand,
                    right: Box::new(self.parse_expr())
                };
                return binary;
            }
            else {
                Expr::Boolean(false)
            }
        }
        else {
            let var = self.expect(Token::IDENTIFIER).parse().unwrap();
            let variable = Expr::Variable(var);
            let operand = self.current();
            if operand == Token::PLUS || operand == Token::MINUS {
                self.advance();
                let binary = Expr::Binary{
                    left: Box::new(variable),
                    operand: operand,
                    right: Box::new(self.parse_expr())
                };
                return binary;
            }
            else if operand == Token::LT || operand == Token::GT || operand == Token::EQ {
                self.advance();
                let binary = Expr::Comparison{
                    left: Box::new(variable),
                    operand: operand,
                    right: Box::new(self.parse_expr())
                };
                return binary;
            }
            else {
                return variable;
            }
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

    pub fn parse_block(&mut self) -> Vec<Statement> {
        let mut statement = Vec::new();
        while self.current_token.as_ref().unwrap().1 != Token::RBRACE {
            statement.push(self.parse_statement());
        }
        statement
    }
    
    pub fn parse_statement(&mut self) -> Statement {
        if self.current_token.as_ref().unwrap().1 == Token::VAR {
            let decl = self.parse_var_decl();
            self.expect(Token::SEMICOLON);
            Statement::VarDecl(decl)
        }
        else if self.current_token.as_ref().unwrap().1 == Token::IDENTIFIER {
            let value = self.parse_expr();
            self.expect(Token::SEMICOLON);
            Statement::Expression(value)
        }
        else if self.current_token.as_ref().unwrap().1 == Token::IF {
            self.expect(Token::IF);
            self.expect(Token::LPAREN);
            let condition = self.parse_expr();
            self.expect(Token::RPAREN);
            self.expect(Token::LBRACE);
            let body = self.parse_block();
            self.expect(Token::RBRACE);
            Statement::If { condition , body }
        }
        else if self.current_token.as_ref().unwrap().1 == Token::WHILE {
            self.expect(Token::WHILE);
            self.expect(Token::LPAREN);
            let condition = self.parse_expr();
            self.expect(Token::RPAREN);
            self.expect(Token::LBRACE);
            let body = self.parse_block();
            self.expect(Token::RBRACE);
            Statement::While { condition , body }
        }
        else if self.current_token.as_ref().unwrap().1 == Token::FOR {
            self.expect(Token::FOR);
            self.expect(Token::LPAREN);
            let intitialization= self.parse_var_decl();
            self.expect(Token::SEMICOLON);
            let condition = self.parse_expr();
            self.expect(Token::SEMICOLON);
            let increment = self.parse_expr();
            self.expect(Token::RPAREN);
            self.expect(Token::LBRACE);
            let mut body = self.parse_block();
            self.expect(Token::RBRACE);
            body.push(Statement::Expression(increment));

            let init = Statement::VarDecl(intitialization);
            let whileloop = Statement::While { condition , body };
            let vec_statements = vec![init, whileloop];
            Statement::Block(vec_statements)
        }
        else {
            panic!("This is not the expeted token, {}", self.current_token.as_ref().unwrap().0);
        }
    }
    
    pub fn parse(&mut self) -> Vec<Statement> {
        let mut statements = Vec::new();
        while !self.check(&Token::EOF) {
            let stmt = self.parse_statement();
            statements.push(stmt);
        }
        self.expect(Token::EOF);
        statements
    }
}

