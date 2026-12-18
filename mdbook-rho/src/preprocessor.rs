use std::{cell::RefCell, path::Path};

use mdbook_driver::{book::Book, errors::Result};
use mdbook_preprocessor::{Preprocessor, PreprocessorContext};
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};

use crate::{Session, grammar::GrammarParser, render::render_rules};

fn collect_rules(text: &str, source_path: &Path, session: &RefCell<Session>) {
    let parser = Parser::new(text);
    let mut current_block = String::new();
    let mut in_grammar_block = false;

    for event in parser {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => {
                let lang = info
                    .split(|c: char| c.is_whitespace() || c == ',')
                    .next()
                    .unwrap_or("");
                if lang.eq_ignore_ascii_case("grammar") {
                    current_block = String::new();
                    in_grammar_block = true;
                }
            }
            Event::Text(text) if in_grammar_block => {
                current_block.push_str(&text);
            }
            Event::End(TagEnd::CodeBlock) if in_grammar_block => {
                in_grammar_block = false;
                let Ok(rules) = GrammarParser::new()
                    .parse(session, source_path, true, &current_block)
                    .inspect_err(|e| eprintln!("error parsing {}: {e}", source_path.display()))
                else {
                    continue;
                };
                let mut sess = session.borrow_mut();
                for rule in rules {
                    if let Some(first) = sess.rules.get(&rule.name) {
                        eprintln!(
                            "duplicate rule {} defined in {}{}",
                            sess.interner.get(rule.name),
                            first.display(),
                            if source_path == first {
                                "".to_string()
                            } else {
                                format!(" and {}", first.display())
                            }
                        );
                    } else {
                        sess.rules.insert(rule.name, source_path.to_path_buf());
                    }
                }
            }
            _ => {}
        }
    }
}

pub struct RhoPreprocessor;

impl Preprocessor for RhoPreprocessor {
    fn name(&self) -> &str {
        "rho"
    }

    fn run(&self, _: &PreprocessorContext, mut book: Book) -> Result<Book> {
        let session = RefCell::new(Session::default());
        book.for_each_chapter_mut(|ch| {
            let Some(source_path) = &ch.source_path else {
                return;
            };
            collect_rules(&ch.content, source_path, &session);
        });
        book.for_each_chapter_mut(|ch| {
            render_rules(ch, &session);
        });
        Ok(book)
    }
}
