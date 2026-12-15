use std::path::PathBuf;

use crate::interner::Symbol;

pub struct GrammarFile {
    pub grammar: Grammar,
    pub path: PathBuf,
}

#[derive(Clone, Debug)]
pub struct Grammar {
    pub doc: String,
    pub rules: Vec<Rule>,
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub name: Symbol,
    pub expr: Expr,
    pub doc: String,
    pub atomic: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kleene {
    ZeroOrMore,
    OneOrMore,
    ZeroOrOne,
}

#[derive(Clone, Debug)]
pub enum Expr {
    Rep(Box<Self>, Kleene),
    Alt(Vec<Self>),
    Seq(Vec<Self>),
    Diff {
        left: Box<Self>,
        right: Box<Self>,
    },
    Range {
        start: String,
        end: String,
        inclusive: bool,
    },
    Rule(Symbol),
    Terminal(String),
    UnicodeProp {
        name: String,
        negated: bool,
    },
}

impl Expr {
    pub fn from_alt(mut alt: Vec<Self>) -> Self {
        if alt.len() == 1 {
            alt.pop().unwrap()
        } else {
            Self::Alt(alt)
        }
    }

    pub fn from_seq(mut seq: Vec<Self>) -> Self {
        if seq.len() == 1 {
            seq.pop().unwrap()
        } else {
            Self::Seq(seq)
        }
    }
}
