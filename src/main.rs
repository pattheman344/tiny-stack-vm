#[derive(Debug)]
enum Instruction{
    Push(i32),
    Add,
    Print,
    Halt,
    Subtract,
    Multiply,
    Divide,
    Negate,
    Duplicate,
    Swap,
    Pop,
    Jump(i32),
    JumpIfZero(usize),
    Equal,
    GreaterThan,
    LessThan,
    Not,
    Store(i32),
    Load(i32),
}

fn main() {
    let mut stack: Vec<i32> = Vec::new();
    let mut memory = vec![0; 256];
    let mut ip = 0;
    let mut program: Vec<Instruction> = Vec::new();
    let source = "
    push 10
    push 5
    add
    dup
    print

    push 3
    sub
    dup
    print

    push 2
    mul
    dup
    print

    push 6
    div
    dup
    print

    neg
    dup
    print

    store 0
    load 0
    push -4
    eq
    dup
    print

    not
    print

    push 8
    push 5
    gt
    print

    push 5
    push 8
    lt
    print

    push 1
    push 2
    swap
    sub
    print

    push 999
    pop

    push 1
    jz 48
    push 111
    print
    jmp 50
    push 222
    print

    push 0
    jz 55
    push 333
    print
    jmp 57
    push 444
    print

    halt
    ";
    for line in source.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.is_empty() {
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
                let parsed_number: i32 = tokens[1].parse().unwrap();
                Instruction::Jump(parsed_number)
            }
            "jz" => {
                let parsed_number: usize = tokens[1].parse().unwrap();
                Instruction::JumpIfZero(parsed_number)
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
