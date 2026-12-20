use std::{cell::RefCell, fmt::Write, path::Path};

use railroad::{
    Choice, Comment, Diagram, Empty, HasAttributes, LabeledBox, Link, Node, NonTerminal, Optional,
    Repeat, Sequence, SimpleEnd, SimpleStart, Stack, Terminal, VerticalGrid, attr_name,
};

use crate::{
    Session,
    ast::{Expr, Kleene, Rule},
    interner::Symbol,
    resolve_link,
};

const RAILROAD_SCALE: f64 = 1.0;

struct RenderCtx<'a> {
    session: &'a RefCell<Session>,
    rule: Symbol,
    path: &'a Path,
}

fn render_expr(expr: &Expr, ctx: &RenderCtx) -> Box<dyn Node> {
    let render = |expr| render_expr(expr, ctx);
    match expr {
        Expr::Any => Box::new(Terminal::new("any character".to_string())),
        Expr::Rep {
            inner,
            kleene,
            greedy,
        } => {
            let rep: Box<dyn Node> = match kleene {
                Kleene::ZeroOrMore => Box::new(Optional::new(Repeat::new(render(inner), Empty))),
                Kleene::OneOrMore => Box::new(Repeat::new(render(inner), Empty)),
                Kleene::ZeroOrOne => Box::new(Optional::new(render(inner))),
            };
            if *greedy {
                rep
            } else {
                Box::new(LabeledBox::new(rep, Comment::new("ungreedy".to_string())))
            }
        }
        Expr::Alt(exprs) => Box::new(Choice::new(exprs.iter().map(render).collect())),
        Expr::Seq(exprs) => {
            let mut lines = vec![vec![]];
            for e in exprs {
                if matches!(e, Expr::Break) {
                    lines.push(vec![]);
                } else {
                    lines.last_mut().unwrap().push(render(e));
                }
            }
            if lines.len() == 1 {
                Box::new(Sequence::new(lines.pop().unwrap()))
            } else {
                Box::new(Stack::new(lines.into_iter().map(Sequence::new).collect()))
            }
        }
        Expr::Diff { left, right } => Box::new(LabeledBox::new(
            render(left),
            Sequence::new(vec![
                Box::new(Comment::new("except".to_string())) as Box<dyn Node>,
                render(right),
                Box::new(Empty),
            ]),
        )),
        Expr::Not(inner) => Box::new(LabeledBox::new(
            render(inner),
            Comment::new("not followed by".to_string()),
        )),
        Expr::Range {
            start,
            end,
            inclusive,
        } => Box::new(Terminal::new(format!(
            "{start} {} {end}",
            if *inclusive { "through" } else { "to" },
        ))),
        &Expr::Rule(sym) => {
            let mut session = ctx.session.borrow_mut();
            let name = session.interner.get(sym).to_string();

            if let Some(uri) = resolve_link(&mut session, ctx.path, ctx.rule, sym) {
                Box::new(Link::new(NonTerminal::new(name), uri))
            } else {
                Box::new(NonTerminal::new(name))
            }
        }
        Expr::Terminal(text) => Box::new(Terminal::new(text.clone())),
        Expr::UnicodeProp { name, negated } => Box::new(Terminal::new(format!(
            r"{}Unicode property `{name}`",
            negated.then_some("Not ").unwrap_or_default(),
        ))),
        Expr::Break => Box::new(Empty),
    }
}

pub fn render_grammar(rules: Vec<Rule>, path: &Path, session: &RefCell<Session>) -> String {
    let mut out = "\n\n".to_string();

    for rule in rules {
        let ctx = RenderCtx {
            session,
            rule: rule.name,
            path,
        };
        let name = session.borrow().interner.get(rule.name).to_string();
        write!(out, "\n\n").unwrap();
        let seq = Sequence::new(vec![
            Box::new(SimpleStart) as Box<dyn Node>,
            render_expr(&rule.expr, &ctx),
            Box::new(SimpleEnd),
        ]);
        let grid = VerticalGrid::new(vec![
            Box::new(Link::new(
                Comment::new(format!(
                    "{name}{}",
                    if rule.atomic { " (atomic)" } else { "" }
                )),
                format!("#{name}"),
            )) as Box<dyn Node>,
            Box::new(seq),
        ]);
        let mut diag = Diagram::new(grid);
        let [w, h] =
            [diag.width(), diag.height()].map(|d| (d as f64 * RAILROAD_SCALE).round() as i64);
        diag.attr(attr_name!("width")).or_insert(w.into());
        diag.attr(attr_name!("height")).or_insert(h.into());
        diag.attr(attr_name!("id"))
            .or_insert(name.try_into().unwrap());
        write!(out, "<div>{diag}</div>").unwrap();
    }
    out
}
