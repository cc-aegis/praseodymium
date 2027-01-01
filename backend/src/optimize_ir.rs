use ir::{Instruction, Operand};

pub(crate) fn minimize(instruction: ir::Instruction) -> Option<ir::Instruction> {
    use ir::TwoOpOpcode as TOO;

    match instruction {
        Instruction::Alloc(name, size, body) => {
            // TODO: fuse redundant allocations
            let body = body.into_iter().flat_map(minimize).collect();
            Some(Instruction::Alloc(name, size, body))
        }
        Instruction::Param(name, size, body) => {
            let body = body.into_iter().flat_map(minimize).collect();
            Some(Instruction::Param(name, size, body))
        }
        Instruction::Result(name, size, body) => {
            let body = body.into_iter().flat_map(minimize).collect();
            Some(Instruction::Result(name, size, body))
        }
        Instruction::TwoOp(TOO::Add | TOO::Sub | TOO::Shl | TOO::Shr, _, Operand::Constant(0)) => {
            None
        }
        Instruction::TwoOp(TOO::Mov | TOO::Sub, Operand::Variable(lhs), Operand::Variable(rhs))
            if lhs == rhs =>
        {
            None
        }
        _ => Some(instruction),
    }
}
