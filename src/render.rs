use std::{fmt::Write, path::Path};

use railroad::{
    Choice, Diagram, Empty, HasAttributes, Node, NonTerminal, Optional, Repeat, Sequence, Terminal,
    Theme, attr_name,
};

use crate::{
    Error, Session,
    ast::{Expr, Grammar, Kleene},
    interner::Interner,
};

const RAILROAD_SCALE: f64 = 1.0;

fn render_expr(expr: &Expr, interner: &Interner) -> Box<dyn Node> {
    let render = |expr| render_expr(expr, interner);
    match expr {
        Expr::Rep(expr, kleene) => match kleene {
            Kleene::ZeroOrMore => Box::new(Optional::new(Repeat::new(render(expr), Empty))),
            Kleene::OneOrMore => Box::new(Repeat::new(render(expr), Empty)),
            Kleene::ZeroOrOne => Box::new(Optional::new(render(expr))),
        },
        Expr::Alt(exprs) => Box::new(Choice::new(exprs.iter().map(render).collect())),
        Expr::Seq(exprs) => Box::new(Sequence::new(exprs.iter().map(render).collect())),
        Expr::Range {
            start,
            end,
            inclusive,
        } => Box::new(Terminal::new(format!(
            "'{start}'..{}'{end}'",
            inclusive.then_some("=").unwrap_or_default()
        ))),
        &Expr::Rule(sym) => Box::new(NonTerminal::new(interner.get(sym).to_string())),
        Expr::Terminal(text) => Box::new(Terminal::new(text.clone())),
        Expr::UnicodeProp { name, negated } => Box::new(Terminal::new(format!(
            r"{}Unicode property `{name}`",
            negated.then_some("Not ").unwrap_or_default()
        ))),
    }
}

pub fn render(grammar: Grammar, path: impl AsRef<Path>, session: &Session) -> String {
    let mut out = grammar.doc + "\n\n";
    let interner = session.interner.read().unwrap();
    for rule in grammar.rules {
        let name = interner.get(rule.name);
        let mut diag =
            Diagram::new_with_stylesheet(render_expr(&rule.expr, &interner), &Theme::Light);
        let [w, h] =
            [diag.width(), diag.height()].map(|d| (d as f64 * RAILROAD_SCALE).round() as i64);
        diag.attr(attr_name!("width")).or_insert(w.into());
        diag.attr(attr_name!("height")).or_insert(h.into());
        write!(out, "## {name}\n\n{}\n\n{diag}\n\n", rule.doc).unwrap();
    }
    out
}
