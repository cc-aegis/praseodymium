use crate::ast::Qualifier;
use crate::error::CompilerResult;
use std::collections::HashMap;
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PraseodymiumType {
    // /// used for implicit types; will cause error if not resolved in ast optimization step
    // Unknown,
    I16,
    U16,
    F16,
    Bool,
    Char,
    Reference(Box<PraseodymiumType>),
    Function(Vec<PraseodymiumType>, Option<Box<PraseodymiumType>>),
    GenericFunction(
        Vec<Qualifier>,
        Vec<PraseodymiumType>,
        Option<Box<PraseodymiumType>>,
    ),
    Struct(Qualifier),
    /// is subtype of every other type
    /// allows implicit conversion for nullptr
    Undefined(usize),
    Any(usize),
    // TODO: make size for any and undefined Option<usize>; default is None; None can be still be used behind pointers
}

impl Display for PraseodymiumType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            PraseodymiumType::I16 => write!(f, "i16"),
            PraseodymiumType::U16 => write!(f, "u16"),
            PraseodymiumType::F16 => write!(f, "f16"),
            PraseodymiumType::Bool => write!(f, "bool"),
            PraseodymiumType::Char => write!(f, "char"),
            PraseodymiumType::Reference(inner) => write!(f, "&{inner}"),
            PraseodymiumType::Function(params, result) => {
                write!(
                    f,
                    "fn({0})",
                    params
                        .iter()
                        .map(PraseodymiumType::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                )?;
                match result {
                    Some(result) => write!(f, " -> {result}"),
                    None => Ok(()),
                }
            }
            PraseodymiumType::GenericFunction(generics, params, result) => {
                write!(
                    f,
                    "fn<{0}>({1})",
                    generics
                        .iter()
                        .map(Qualifier::to_string)
                        .collect::<Vec<_>>()
                        .join(", "),
                    params
                        .iter()
                        .map(PraseodymiumType::to_string)
                        .collect::<Vec<_>>()
                        .join(", "),
                )?;
                match result {
                    Some(result) => write!(f, " -> {result}"),
                    None => Ok(()),
                }
            }
            PraseodymiumType::Struct(name) => write!(f, "{name}"),
            // TODO: SpecifiedStruct
            PraseodymiumType::Undefined(size) => write!(f, "undefined[{size}]"),
            PraseodymiumType::Any(size) => write!(f, "any[{size}]"),
        }
    }
}

// TODO: Result -> Option
impl PraseodymiumType {
    pub fn size(
        &self,
        structs: &HashMap<Qualifier, Vec<(Qualifier, PraseodymiumType)>>,
    ) -> CompilerResult<usize> {
        match self {
            PraseodymiumType::I16
            | PraseodymiumType::U16
            | PraseodymiumType::F16
            | PraseodymiumType::Bool
            | PraseodymiumType::Char
            | PraseodymiumType::Reference(_)
            | PraseodymiumType::Function(_, _)
            | PraseodymiumType::GenericFunction(_, _, _) => Ok(1),
            PraseodymiumType::Struct(name) => match structs.get(name) {
                Some(fields) => fields
                    .iter()
                    .map(|(_, field_type)| field_type.size(structs))
                    .sum(),
                None => todo!(),
            },
            PraseodymiumType::Undefined(size) | PraseodymiumType::Any(size) => Ok(*size),
        }
    }

    // TODO: generic functions
    pub fn is_subtype_of(
        &self,
        other: &PraseodymiumType,
        structs: &HashMap<Qualifier, Vec<(Qualifier, PraseodymiumType)>>,
    ) -> CompilerResult<bool> {
        match (self, other) {
            (PraseodymiumType::U16, PraseodymiumType::I16) => Ok(true),
            (PraseodymiumType::Undefined(size), rhs) => Ok(*size == rhs.size(structs)?),
            (lhs, PraseodymiumType::Any(size)) => Ok(lhs.size(structs)? == *size),
            (PraseodymiumType::Reference(box PraseodymiumType::Undefined(_)), _) => Ok(true),
            (PraseodymiumType::Reference(lhs), PraseodymiumType::Reference(rhs)) => {
                lhs.is_subtype_of(rhs.as_ref(), structs)
            }
            (lhs, rhs) => Ok(*lhs == *rhs),
        }
    }
}
