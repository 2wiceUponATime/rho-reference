use std::{fmt::Write, path::Path};

use pulldown_cmark::{BrokenLink, CowStr, Options, Parser};
use pulldown_cmark_to_cmark::cmark;
use railroad::{
    Choice, Comment, Diagram, Empty, HasAttributes, LabeledBox, Link, Node, NonTerminal, Optional,
    Repeat, Sequence, Terminal, Theme, attr_name,
};

use crate::{
    Session,
    ast::{Expr, Grammar, Kleene},
    interner::Symbol,
    resolve_link,
};

const RAILROAD_SCALE: f64 = 1.0;
const ATOMIC_DOC: &'static str =
    "_This rule is atomic&mdash;there is no implicit whitespace between parts._\n\n";

struct RenderCtx<'a> {
    session: &'a Session,
    rule: Symbol,
    path: &'a Path,
}

fn render_expr(expr: &Expr, ctx: &RenderCtx) -> Box<dyn Node> {
    let render = |expr| render_expr(expr, ctx);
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
        &Expr::Rule(sym) => {
            let name = ctx.session.interner.read().unwrap().get(sym).to_string();
            let Some(uri) = resolve_link(ctx.session, ctx.path, ctx.rule, sym) else {
                return Box::new(NonTerminal::new(name));
            };
            Box::new(Link::new(NonTerminal::new(name), uri))
        }
        Expr::Terminal(text) => Box::new(Terminal::new(text.clone())),
        Expr::UnicodeProp { name, negated } => Box::new(Terminal::new(format!(
            r"{}Unicode property `{name}`",
            negated.then_some("Not ").unwrap_or_default()
        ))),
        Expr::Diff { left, right } => Box::new(LabeledBox::new(
            render(left),
            Sequence::new(vec![
                Box::new(Comment::new("except".to_string())) as Box<dyn Node>,
                render(right),
            ]),
        )),
    }
}

fn resolve_links(input: String, ctx: &RenderCtx) -> String {
    let parser = Parser::new_with_broken_link_callback(
        &input,
        Options::empty(),
        Some(|link: BrokenLink| {
            let to = ctx
                .session
                .interner
                .write()
                .unwrap()
                .intern(&link.reference);
            resolve_link(ctx.session, ctx.path, ctx.rule, to)
                .map(|uri| (CowStr::from(uri), CowStr::from("")))
        }),
    );
    let mut out = String::new();
    cmark(parser, &mut out, Options::empty()).unwrap();
    out
}

pub fn render(grammar: Grammar, session: &Session, path: impl AsRef<Path>) -> String {
    let mut out = grammar.doc + "\n\n";
    for rule in grammar.rules {
        let ctx = RenderCtx {
            session,
            rule: rule.name,
            path: path.as_ref(),
        };
        write!(
            out,
            "## {}\n\n",
            session.interner.read().unwrap().get(rule.name)
        )
        .unwrap();
        let mut diag = Diagram::new_with_stylesheet(render_expr(&rule.expr, &ctx), &Theme::Light);
        let [w, h] =
            [diag.width(), diag.height()].map(|d| (d as f64 * RAILROAD_SCALE).round() as i64);
        diag.attr(attr_name!("width")).or_insert(w.into());
        diag.attr(attr_name!("height")).or_insert(h.into());
        write!(
            out,
            "{}{}\n\n{diag}\n\n",
            rule.atomic.then_some(ATOMIC_DOC).unwrap_or_default(),
            resolve_links(rule.doc, &ctx)
        )
        .unwrap();
    }
    out
}
