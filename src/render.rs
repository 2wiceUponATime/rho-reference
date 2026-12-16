use std::{fmt::Write, path::Path};

use pulldown_cmark::{BrokenLink, CowStr, Options, Parser};
use pulldown_cmark_to_cmark::cmark;
use railroad::{
    Choice, Comment, Diagram, Empty, End, HasAttributes, LabeledBox, Link, Node, NonTerminal,
    Optional, Repeat, Sequence, Start, Terminal, Theme, attr_name,
};
use regex::Regex;

use crate::{
    Session,
    ast::{Expr, Grammar, Kleene},
    interner::Symbol,
    resolve_link,
};

const RAILROAD_SCALE: f64 = 1.0;
const ATOMIC_DOC: &str =
    "_This rule is atomic&mdash;there is no implicit whitespace between parts._\n\n";

struct RenderCtx<'a> {
    session: &'a Session,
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
        Expr::Seq(exprs) => Box::new(Sequence::new(exprs.iter().map(render).collect())),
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
    }
}

const MARKDOWN_OPTIONS: Options = Options::ENABLE_TABLES
    .union(Options::ENABLE_FOOTNOTES)
    .union(Options::ENABLE_STRIKETHROUGH)
    .union(Options::ENABLE_TASKLISTS)
    .union(Options::ENABLE_HEADING_ATTRIBUTES)
    .union(Options::ENABLE_DEFINITION_LIST)
    .union(Options::ENABLE_GFM);

fn resolve_links(input: String, ctx: &RenderCtx) -> String {
    let parser = Parser::new_with_broken_link_callback(
        &input,
        MARKDOWN_OPTIONS,
        Some(|link: BrokenLink| {
            if !Regex::new(r"(?i)^[a-z_][a-z\d_]*$")
                .unwrap()
                .is_match(&link.reference)
            {
                return None;
            }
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
    cmark(parser, &mut out, MARKDOWN_OPTIONS).unwrap();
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
        let seq = Sequence::new(vec![
            Box::new(Start) as Box<dyn Node>,
            render_expr(&rule.expr, &ctx),
            Box::new(End),
        ]);
        let mut diag = Diagram::new_with_stylesheet(seq, &Theme::Light);
        let [w, h] =
            [diag.width(), diag.height()].map(|d| (d as f64 * RAILROAD_SCALE).round() as i64);
        diag.attr(attr_name!("width")).or_insert(w.into());
        diag.attr(attr_name!("height")).or_insert(h.into());
        write!(
            out,
            "{}{}\n\n{diag}\n\n",
            if rule.atomic { ATOMIC_DOC } else { "" },
            resolve_links(rule.doc, &ctx)
        )
        .unwrap();
    }
    out
}
