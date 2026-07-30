use crate::lexer::Token;

#[derive(Debug, PartialEq)]
pub enum Expression {
    Number(i32),
    Binary(Box<Expression>, BinaryOperator, Box<Expression>,),
}

#[derive(Debug, PartialEq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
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
        self.parse_addition()
    }

    pub fn parse_addition(&mut self) -> Expression {
        let mut left = self.parse_multiplication();

        while (self.tokens[self.position] == Token::Plus) || (self.tokens[self.position] == Token::Minus) {
            let operator = match self.tokens[self.position] {
                Token::Plus => BinaryOperator::Add,
                Token::Minus => BinaryOperator::Subtract,
                _ => unreachable!(),
            };
            self.position += 1;
            let right = self.parse_multiplication();
            left = Expression::Binary(Box::new(left), operator, Box::new(right));
        }

        left
    }

    pub fn parse_multiplication(&mut self) -> Expression {
        let mut left = self.parse_primary();

        while (self.tokens[self.position] == Token::Star) || (self.tokens[self.position] == Token::Slash) {
            let operator = match self.tokens[self.position] {
                Token::Star => BinaryOperator::Multiply,
                Token::Slash => BinaryOperator::Divide,
                _ => unreachable!(),
            };
            self.position += 1;
            let right = self.parse_primary();
            left = Expression::Binary(Box::new(left), operator, Box::new(right));
        }
        left
    }


    pub fn parse_primary(&mut self) -> Expression {
        let current = &self.tokens[self.position];
        match current {
            Token::Number(value) => {
                let value = *value;
                self.position += 1;
                Expression::Number(value)
            }
            Token::LeftParentheses => {
                self.position += 1;
                let expression = self.parse_expression();

                if self.tokens[self.position] != Token::RightParentheses {
                    panic!("Expected ')'");
                }
                self.position += 1;
                expression
            }
            _ => panic!("Expected a number"),
        }
    }
}

