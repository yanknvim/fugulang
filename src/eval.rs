use crate::parser::{Tree, Op};

pub fn eval(t: Tree) -> i64 {
    match t {
        Tree::BinOp(Op::Add, lhs, rhs) => eval(*lhs) + eval(*rhs),
        Tree::BinOp(Op::Sub, lhs, rhs) => eval(*lhs) - eval(*rhs),
        Tree::BinOp(Op::Mul, lhs, rhs) => eval(*lhs) * eval(*rhs),
        Tree::BinOp(Op::Div, lhs, rhs) => eval(*lhs) / eval(*rhs),
        Tree::Numeric(x) => x,
    }
}
