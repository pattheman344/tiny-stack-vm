mod assembler;
mod instruction;
mod vm;

use std::fs;

fn main() {
    let file_path = "program.pasm";
    let source = fs::read_to_string(file_path).expect("Failed to read program.pasm");
    let program = assembler::assemble(&source);
    vm::run(program);
}
