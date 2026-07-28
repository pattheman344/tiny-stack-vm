use crate::lexer::Token;

#[derive(Debug, PartialEq)]
pub enum Expression {
    Number(i32),
}

#[derive(Debug, PartialEq)]
pub enum Statement {
    Print(Expression),
}

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }
    pub fn parse_program(&mut self) -> Vec<Statement> {
        let mut statement_list: Vec<Statement> = Vec::new();
        while self.tokens[self.position] != Token::EndOfFile {
            let statement = self.parse_statement(); 
            statement_list.push(statement);
        }
        statement_list
    }

    pub fn parse_statement(&mut self) -> Statement {
        let current = &self.tokens[self.position];
        if *current == Token::Print {
            self.position += 1;
            let expression = self.parse_expression();
            return Statement::Print(expression);
        } else {
            panic!("error, couldn't parse statement.");
        }
    }

    pub fn parse_expression(&mut self) -> Expression {
        let current = &self.tokens[self.position];
        match current {
            Token::Number(value) => {
                let value = *value;
                self.position += 1;
                Expression::Number(value)
            }
            _ => panic!("Expected a number"),
        }
    }
}

