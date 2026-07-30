mod lexer;
mod parser;
mod compiler;
mod instruction;
mod vm;

use lexer::{Lexer, Token};
use parser::Parser;
use compiler::*;
use std::fs;

fn main() {
    let source = fs::read_to_string("program.pat");
    let mut lexer = Lexer::new(source.expect("couldn't find program.pasm"));

    let mut tokens = Vec::new();

    loop {
        let token = lexer.next_token();
        let is_eof = token == Token::EndOfFile;

        tokens.push(token);

        if is_eof {
            break;
        }
    }

    let mut parser = Parser::new(tokens);
    let program = parser.parse_program();
    let compiled_program = compile_program(program);
    let vm = vm::run(compiled_program);

    println!("{:#?}", vm);
}
