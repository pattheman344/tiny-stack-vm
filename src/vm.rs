use crate::instruction::Instruction;

pub(crate) fn run(program: Vec<Instruction>) {
    let mut stack: Vec<i32> = Vec::new();
    let mut memory = vec![0; 256];
    let mut ip = 0;
    while ip < program.len() {
        match &program[ip]{
            Instruction::Push(value) => {
                stack.push(*value);
                ip += 1;
            }
            Instruction::Add => {
                let right_hand_operand = stack.pop().unwrap();
                let left_hand_operand = stack.pop().unwrap();
                let result = left_hand_operand + right_hand_operand;
                stack.push(result);
                ip += 1;
            }
            Instruction::Print => {
                if let Some(result) = stack.pop() {
                    println!("IP: {}, Result: {}", ip, result);
                }
                ip += 1;
            }
            Instruction::Halt => {
                break;
            }
            Instruction::Subtract => {
                let right_hand_operand = stack.pop().unwrap();
                let left_hand_operand = stack.pop().unwrap();
                let result = left_hand_operand - right_hand_operand;
                stack.push(result);
                ip += 1;
            }
            Instruction::Multiply => {
                let right_hand_operand = stack.pop().unwrap();
                let left_hand_operand = stack.pop().unwrap();
                let result = left_hand_operand * right_hand_operand;
                stack.push(result);
                ip += 1;
            }
            Instruction::Divide => {
                let right_hand_operand = stack.pop().unwrap();
                let left_hand_operand = stack.pop().unwrap();
                let result = left_hand_operand / right_hand_operand;
                stack.push(result);
                ip += 1;
            }
            Instruction::Negate => {
                let value = stack.pop().unwrap();
                let negated_value = -value;
                stack.push(negated_value);
                ip += 1;
            }
            Instruction::Duplicate => {
                if stack.is_empty() {
                    panic!("Duplicate needs one value !");
                } else {
                    let duplicate_value = stack.last().unwrap();
                    stack.push(*duplicate_value);
                }
                ip += 1;
            }
            Instruction::Swap => {
                let value1 = stack.pop().unwrap();
                let value2 = stack.pop().unwrap();
                stack.push(value1);
                stack.push(value2);
                ip += 1;
            }
            Instruction::Pop => {
                stack.pop();
                ip += 1;
            }
            Instruction::Jump(target) => {
                ip = *target as usize;
            }
            Instruction::JumpIfZero(target) => {
                let top_value = stack.pop().unwrap();
                if top_value == 0 {
                    ip = *target as usize;
                } else {
                    ip += 1;
                }
            }
            Instruction::Equal => {
                let value1 = stack.pop().unwrap();
                let value2 = stack.pop().unwrap();
                if value1 == value2 {
                    stack.push(1);
                } else {
                    stack.push(0);
                }
                ip += 1;
            }
            Instruction::GreaterThan => {
                let right_hand_operand = stack.pop().unwrap();
                let left_hand_operand = stack.pop().unwrap();
                if left_hand_operand > right_hand_operand {
                    stack.push(1);
                } else {
                    stack.push(0);
                }
                ip += 1;
            }
            Instruction::LessThan => {
                let right_hand_operand = stack.pop().unwrap();
                let left_hand_operand = stack.pop().unwrap();
                if left_hand_operand < right_hand_operand {
                    stack.push(1);
                } else {
                    stack.push(0);
                }
                ip += 1;
            }
            Instruction::Not => {
                let value1 = stack.pop().unwrap();
                if value1 == 0 {
                    stack.push(1);
                } else {
                    stack.push(0);
                }
                ip += 1;
            }
            Instruction::Store(index) => {
                let popped_value = stack.pop().unwrap();
                memory[*index as usize] = popped_value;
                ip += 1;
            }
            Instruction::Load(index) => {
                let memory_index = memory[*index as usize];
                stack.push(memory_index);
                ip += 1;
            }
        }
    }
}
