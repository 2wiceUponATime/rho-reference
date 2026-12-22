use std::{cell::RefCell, fmt::Write, ops::Range, path::Path};

use mdbook_driver::{
    book::{Book, Chapter},
    errors::Result,
};
use mdbook_preprocessor::{Preprocessor, PreprocessorContext};
use pulldown_cmark::{
    Alignment, CodeBlockKind, Event, Options, Parser, Tag, TagEnd, html::push_html,
};
use pulldown_cmark_to_cmark::cmark;

use crate::{Session, grammar::GrammarParser, render::render_grammar};

#[derive(Debug)]
struct TableCell<'a> {
    events: Vec<Event<'a>>,
    is_ditto: bool,
    row_span: usize,
}

#[derive(Debug)]
struct Table<'a> {
    alignments: Vec<Alignment>,
    head: Vec<TableCell<'a>>,
    body: Vec<Vec<TableCell<'a>>>,
}

impl Table<'_> {
    pub const fn new(alignments: Vec<Alignment>) -> Self {
        Self {
            alignments,
            head: vec![],
            body: vec![],
        }
    }

    // Merge any ditto cells with the cell above.
    pub fn merge(&mut self) {
        for r in (1..self.body.len()).rev() {
            let (above, below) = self.body.split_at_mut(r);
            for (top, cell) in above.last_mut().unwrap().iter_mut().zip(&mut below[0]) {
                if cell.is_ditto {
                    top.row_span += std::mem::take(&mut cell.row_span);
                }
            }
        }
    }

    fn render_row(out: &mut String, row: Vec<TableCell>, alignments: &[Alignment]) {
        out.push_str("<tr>");
        for (cell, align) in row.into_iter().zip(alignments) {
            if cell.row_span == 0 {
                continue;
            }

            out.push_str("<td");
            if cell.row_span > 1 {
                write!(out, " rowspan=\"{}\"", cell.row_span).unwrap();
            }
            match align {
                Alignment::None => {}
                Alignment::Left => out.push_str(" align=\"left\""),
                Alignment::Center => out.push_str(" align=\"center\""),
                Alignment::Right => out.push_str(" align=\"right\""),
            }
            out.push('>');

            push_html(out, cell.events.into_iter());
            out.push_str("</td>");
        }
        out.push_str("</tr>");
    }

    pub fn render(self) -> String {
        let mut out = "\n\n<table><thead>".to_owned();
        Self::render_row(&mut out, self.head, &self.alignments);
        out.push_str("</thead><tbody>");
        for row in self.body {
            Self::render_row(&mut out, row, &self.alignments);
        }
        out.push_str("</tbody></table>\n\n");
        out
    }
}

#[derive(Default)]
struct TablePreprocessor<'a> {
    src: &'a str,
    table: Option<Table<'a>>,
}

impl<'a> TablePreprocessor<'a> {
    pub const fn new(src: &'a str) -> Self {
        Self { src, table: None }
    }

    pub fn push(&mut self, event: Event<'a>, range: Range<usize>) -> Option<Event<'a>> {
        let Some(table) = &mut self.table else {
            return if let Event::Start(Tag::Table(alignments)) = event {
                self.table = Some(Table::new(alignments));
                None
            } else {
                Some(event)
            };
        };
        match event {
            Event::End(TagEnd::Table) => {
                let mut table = self.table.take()?;
                table.merge();
                return Some(Event::Html(table.render().into()));
            }
            Event::Start(Tag::TableRow) => table.body.push(vec![]),
            Event::Start(Tag::TableCell) => {
                let row = table.body.last_mut().unwrap_or(&mut table.head);
                row.push(TableCell {
                    events: vec![],
                    is_ditto: self.src[range].trim() == "\"",
                    row_span: 1,
                });
            }
            Event::Start(Tag::TableHead)
            | Event::End(TagEnd::TableHead | TagEnd::TableRow | TagEnd::TableCell) => {}
            inline => {
                let row = table.body.last_mut().unwrap_or(&mut table.head);
                if let Some(cell) = row.last_mut() {
                    cell.events.push(inline);
                }
            }
        }
        None
    }
}

pub const CMARK_OPTIONS: Options = Options::ENABLE_TABLES
    .union(Options::ENABLE_FOOTNOTES)
    .union(Options::ENABLE_STRIKETHROUGH)
    .union(Options::ENABLE_TASKLISTS)
    .union(Options::ENABLE_HEADING_ATTRIBUTES)
    .union(Options::ENABLE_DEFINITION_LIST)
    .union(Options::ENABLE_GFM);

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
                                format!(" and {}", source_path.display())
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

fn preprocess(ch: &mut Chapter, session: &RefCell<Session>) {
    let Some(source_path) = &ch.source_path else {
        return;
    };
    let parser = Parser::new_ext(&ch.content, CMARK_OPTIONS);
    let mut current_block = String::new();
    let mut in_grammar_block = false;
    let mut table = TablePreprocessor::new(&ch.content);

    let events = parser.into_offset_iter().filter_map(|(event, range)| {
        match &event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => {
                let lang = info
                    .split(|c: char| c.is_whitespace() || c == ',')
                    .next()
                    .unwrap_or("");
                if lang.eq_ignore_ascii_case("grammar") {
                    current_block = String::new();
                    in_grammar_block = true;
                    return None;
                }
            }
            Event::Text(text) if in_grammar_block => {
                current_block.push_str(text);
                return None;
            }
            Event::End(TagEnd::CodeBlock) if in_grammar_block => {
                in_grammar_block = false;
                // TODO: avoid re-parsing
                return GrammarParser::new()
                    .parse(session, source_path, false, &current_block)
                    .ok()
                    .map(|rules| Event::Html(render_grammar(rules, source_path, session).into()));
            }
            _ => {}
        }
        table.push(event, range)
    });

    const STYLE: &str = concat!("<style>", include_str!("railroad.css"), "</style>\n\n");

    let mut out = String::with_capacity(STYLE.len() + ch.content.len());
    out.push_str(STYLE);

    cmark(events, &mut out, CMARK_OPTIONS).unwrap();
    ch.content = out;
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
            preprocess(ch, &session);
        });
        Ok(book)
    }
}
