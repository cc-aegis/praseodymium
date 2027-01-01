use crate::ast::compilation::context::Context;
use crate::ast::compilation::{Compilable, ConstCompilable, ConstContext};
use crate::ast::expression::optimize::{OptimizeExpression, OptimizeRangedExpression};
use crate::ast::{Expression, PraseodymiumType};
use crate::error::CompilerResult;
use crate::ranged::Ranged;
use ir::Operand;

#[derive(Debug, Clone, PartialEq)]
pub struct Array {
    pub elements: Vec<Ranged<Expression>>,
}

impl Compilable for Array {
    fn compile(
        &self,
        _ctx: &mut Context,
        _then: &mut dyn FnMut(&Operand, &PraseodymiumType, &mut Context) -> CompilerResult<()>,
    ) -> CompilerResult<()> {
        todo!("can only be const")
    }

    fn compile_mut(
        &self,
        _ctx: &mut Context,
        _then: &mut dyn FnMut(&Operand, &PraseodymiumType, &mut Context) -> CompilerResult<()>,
    ) -> CompilerResult<()> {
        todo!("can only be const")
    }

    fn compile_unit(&self, _ctx: &mut Context) -> CompilerResult<()> {
        todo!("can only be const")
    }

    fn compile_into(
        &self,
        _ctx: &mut Context,
        _operand: &Operand,
    ) -> CompilerResult<PraseodymiumType> {
        todo!("can only be const")
    }
}

impl ConstCompilable for Array {
    fn compile_const(
        &self,
        _ctx: &mut ConstContext,
    ) -> CompilerResult<(Operand, PraseodymiumType)> {
        todo!("can only be ref")
    }
}

impl OptimizeExpression for Array {
    fn optimize(self) -> Expression {
        let elements = self
            .elements
            .into_iter()
            .map(Ranged::<Expression>::optimize)
            .collect();
        Expression::Array(Box::new(Array { elements }))
    }
}
