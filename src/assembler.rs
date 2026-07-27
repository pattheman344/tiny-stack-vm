use std::collections::HashMap;

use crate::instruction::Instruction;

pub(crate) fn assemble(source: &str) -> Vec<Instruction> {
    let mut program: Vec<Instruction> = Vec::new();
    let mut instruction_index = 0;
    let mut label_hash_map: HashMap<String, usize> = HashMap::new();
    for line in source.lines() {
        let clean_line = line.trim();
        if clean_line.is_empty() {
            continue;
        } else if clean_line.ends_with(":") {
            let label = clean_line.trim_end_matches(':');
            label_hash_map.insert(String::from(label), instruction_index);
        } else {
            instruction_index += 1;
        }
    }
    for line in source.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.is_empty() {
            continue;
        }
        if tokens[0].ends_with(':') {
            continue;
        }
        let instruction =  match tokens[0] {
            "push" => {
                let parsed_number: i32 = tokens[1].parse().unwrap();
                Instruction::Push(parsed_number)
            }
            "add" => {
                Instruction::Add
            }
            "print" => {
                Instruction::Print
            }
            "halt" => {
                Instruction::Halt
            }
            "sub" => {
                Instruction::Subtract
            }
            "mul" => {
                Instruction::Multiply
            }
            "div" => {
                Instruction::Divide
            }
            "neg" => {
                Instruction::Negate
            }
            "dup" => {
                Instruction::Duplicate
            }
            "swap" => {
                Instruction::Swap
            }
            "pop" => {
                Instruction::Pop
            }
            "jmp" => {
                match tokens[1].parse::<i32>() {
                    Ok(number) => Instruction::Jump(number),
                    Err(_) => {
                        let target = label_hash_map.get(tokens[1]).expect("Unknown Label");

                        Instruction::Jump(*target as i32)
                    }
                }
            }
            "jz" => {
                match tokens[1].parse::<i32>() {
                    Ok(number) => Instruction::JumpIfZero(number as usize),
                    Err(_) => {
                        let target = label_hash_map.get(tokens[1]).expect("Unknown Label");
                        Instruction::JumpIfZero(*target)
                    }
                }
            }
            "eq" => {
                Instruction::Equal
            }
            "gt" => {
                Instruction::GreaterThan
            }
            "lt" => {
                Instruction::LessThan
            }
            "not" => {
                Instruction::Not
            }
            "store" => {
                let parsed_number: i32 = tokens[1].parse().unwrap();
                Instruction::Store(parsed_number)
            }
            "load" => {
                let parsed_number: i32 = tokens[1].parse().unwrap();
                Instruction::Load(parsed_number)
            }
            _ => panic!("Unknown instruction")
        };
        program.push(instruction);
    }
    program
}
