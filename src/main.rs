use std::fs;

use lalrpop_util::lalrpop_mod;

use crate::interner::Interner;

mod ast;
mod interner;

lalrpop_mod!(grammar);

fn main() {
    let mut interner = Interner::new();
    let src = fs::read_to_string("syntax/lexical.grammar").unwrap();
    println!(
        "{:#?}",
        grammar::ProgramParser::new()
            .parse(&mut interner, &src)
            .unwrap()
    );
}
