mod assembler;
mod compiler;
mod instruction;
mod lexer;
mod parser;
mod vm;

use compiler::compile_program;
use lexer::{Lexer, Token};
use parser::Parser;
use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let file_path = env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("program.pat"));
    let source = fs::read_to_string(&file_path)
        .unwrap_or_else(|error| panic!("Failed to read {file_path}: {error}"));

    let program = match Path::new(&file_path)
        .extension()
        .and_then(|extension| extension.to_str())
    {
        Some("pat") => compile_pat(source),
        Some("pasm") => assembler::assemble(&source),
        _ => panic!("Expected a .pat or .pasm input file"),
    };

    let vm = vm::run(program);
    println!("{:#?}", vm);
}

fn compile_pat(source: String) -> Vec<instruction::Instruction> {
    let mut lexer = Lexer::new(source);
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
    compile_program(program)
}
