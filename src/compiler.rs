use crate::instruction::Instruction;
use crate::parser::Statement;
use crate::parser::Expression;
use crate::parser::BinaryOperator;

pub fn compile_program(program: Vec<Statement>) -> Vec<Instruction> {
    let mut ins_list: Vec<Instruction> = Vec::new();

    for statement in program {
        match statement {
            Statement::Print(expression) => {
                compile_expression(expression, &mut ins_list);
                ins_list.push(Instruction::Print);
            }
        }
    }

    ins_list.push(Instruction::Halt);
    ins_list
}

pub fn compile_expression(expression: Expression, instructions: &mut Vec<Instruction>) {
    match expression {
        Expression::Number(value) => {
            instructions.push(Instruction::Push(value));
        }
        Expression::Binary(left, operator, right) => {
            compile_expression(*left, instructions);
            compile_expression(*right, instructions);

            let instruction = match operator {
                BinaryOperator::Add => Instruction::Add,
                BinaryOperator::Subtract => Instruction::Subtract,
                BinaryOperator::Multiply => Instruction::Multiply,
                BinaryOperator::Divide => Instruction::Divide,
            };
            instructions.push(instruction);
        }
    };
}
