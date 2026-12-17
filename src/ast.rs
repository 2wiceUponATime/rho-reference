use std::path::{Path, PathBuf};

use unescape_zero_copy::{Unescape, default_escape_sequence};

use crate::{Error, Session, interner::Symbol};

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
    Any,
    Rep {
        inner: Box<Self>,
        kleene: Kleene,
        greedy: bool,
    },
    Alt(Vec<Self>),
    Seq(Vec<Self>),
    Diff {
        left: Box<Self>,
        right: Box<Self>,
    },
    Not(Box<Self>),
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

pub fn trim_space_prefix(s: &str) -> &str {
    s.strip_prefix(' ').unwrap_or(s)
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

pub fn bake(from: &str, session: &Session, path: impl AsRef<Path>) -> String {
    if memchr::memchr(b'\\', from.as_bytes()).is_none() {
        return from.to_string();
    }
    let mut out = String::with_capacity(from.len());
    for res in Unescape::new(default_escape_sequence, from) {
        match res {
            Ok('\n') => out.push_str(r"\n"),
            Ok('\r') => out.push_str(r"\r"),
            Ok('\t') => out.push_str(r"\t"),
            Ok('\0') => out.push_str(r"\0"),
            Ok(c) => out.push(c),
            Err(e) => session
                .errors
                .write()
                .unwrap()
                .push(Error::BadEscape(e, path.as_ref().to_path_buf())),
        }
    }
    out
}
