use crate::ast::compilation::Compilable;
use crate::ast::compilation::context::Context;
use crate::ast::optimize::OptimizeExpression;
use crate::ast::{Expression, PraseodymiumType};
use crate::error::CompilerResult;
use crate::ranged::Ranged;
use ir::Operand;

#[derive(Debug, Clone, PartialEq)]
pub struct StringConstant {
    pub value: Ranged<String>,
}

impl Compilable for StringConstant {
    fn compile(
        &self,
        _ctx: &mut Context,
        _then: &mut dyn FnMut(&Operand, &PraseodymiumType, &mut Context) -> CompilerResult<()>,
    ) -> CompilerResult<()> {
        todo!()
    }

    fn compile_mut(
        &self,
        _ctx: &mut Context,
        _then: &mut dyn FnMut(&Operand, &PraseodymiumType, &mut Context) -> CompilerResult<()>,
    ) -> CompilerResult<()> {
        todo!()
    }

    fn compile_unit(&self, _ctx: &mut Context) -> CompilerResult<()> {
        todo!()
    }

    fn compile_into(
        &self,
        _ctx: &mut Context,
        _operand: &Operand,
    ) -> CompilerResult<PraseodymiumType> {
        todo!()
    }
}

impl OptimizeExpression for StringConstant {
    fn optimize(self) -> Expression {
        Expression::StringConstant(Box::new(self))
    }
}
