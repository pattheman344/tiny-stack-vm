#[derive(Debug, PartialEq)]
pub enum Token{
    Print,
    Number(i32),
    Plus,
    Minus,
    Star,
    Slash,
    LeftParentheses,
    RightParentheses,
    EndOfFile,
}

pub struct Lexer{
    source: Vec<char>,
    position: usize,
}

impl Lexer {
    pub fn new(source: String) -> Self{
        Self {
            source: source.chars().collect(),
            position: 0,
        }
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        if self.position >= self.source.len() {
            return Token::EndOfFile;
        }

        let current = self.source[self.position];

        if current.is_ascii_digit() {
            return self.read_number();
        }
        if current.is_ascii_alphabetic() {
            return self.read_word();
        }
        if current == '+' {
            self.position += 1;
            return Token::Plus;
        } else if current == '-' {
            self.position += 1;
            return Token::Minus;
        } else if current == '*' {
            self.position += 1;
            return Token::Star;
        } else if current == '/' {
            self.position += 1;
            return Token::Slash;
        } else if current == '(' {
            self.position += 1;
            return Token::LeftParentheses;
        } else if current == ')' {
            self.position += 1;
            return Token::RightParentheses;
        } else {
            panic!("Unexpected character: {}", current);
        }
    }

    fn skip_whitespace(&mut self) {
        while (self.position < self.source.len()) && self.source[self.position].is_whitespace() {
            self.position += 1;
        }
    }

    fn read_number(&mut self) -> Token {
        let start = self.position;

        while (self.position < self.source.len()) && self.source[self.position].is_ascii_digit() {
            self.position += 1;
        }

        let text: String = self.source[start..self.position].iter().collect();
        let value: i32 = text.parse().unwrap();

        Token::Number(value)
    }

    fn read_word(&mut self) -> Token {
        let start = self.position;
        while (self.position < self.source.len()) && self.source[self.position].is_ascii_alphabetic() {
            self.position += 1;
        }

        let word: String = self.source[start..self.position].iter().collect();

        if word == "print" {
            return Token::Print;
        }

        panic!("Unknown word: {}", word);
    }
}
