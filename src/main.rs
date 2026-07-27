/*
mod assembler;
mod instruction;
mod vm;
mod lexer;

use std::fs;
fn main() {
    let file_path = "program.pasm";
    let source = fs::read_to_string(file_path).expect("Failed to read program.pasm");
    let program = assembler::assemble(&source);
    vm::run(program);
    
}
*/
mod lexer;

use lexer::{Lexer, Token};

fn main() {
    let source = String::from("print 12 + 3 * (4 - 1)");
    let mut lexer = Lexer::new(source);

    loop {
        let token = lexer.next_token();
        println!("{:?}", token);

        if token == Token::EndOfFile {
            break;
        }
    }
}