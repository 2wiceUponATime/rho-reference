use std::{
    collections::HashMap,
    io,
    path::{Path, PathBuf},
    process,
    sync::{Arc, RwLock},
};

use futures::{StreamExt, stream};
use lalrpop_util::lalrpop_mod;
use mdbook_driver::MDBook;
use pathdiff::diff_paths;
use tokio::{fs, task::JoinSet};

use crate::{
    ast::GrammarFile,
    grammar::GrammarParser,
    interner::{Interner, Symbol},
    render::render,
};

mod ast;
mod interner;
mod render;

lalrpop_mod!(grammar);

const SYNTAX_DIR: &str = "syntax";
const SYNTAX_SRC_DIR: &str = "syntax/src";

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("error reading {1}: {0}")]
    Io(io::Error, PathBuf),
    #[error("error parsing {1}: {0}")]
    Parse(lalrpop_util::ParseError<usize, String, String>, PathBuf),
    #[error(
        "duplicate rule `{name}`\ndefined in {first}{}",
        second
            .as_ref()
            .map(|p| format!(" and {}", p.display()))
            .unwrap_or_default(),
    )]
    DuplicateRule {
        name: String,
        first: PathBuf,
        second: Option<PathBuf>,
    },
    #[error(transparent)]
    MDBook(mdbook_driver::errors::Error),
    #[error("unused grammar: {0}")]
    UnusedGrammar(PathBuf),
    #[error("could not find rule {name}\nreferenced by {reference} in {file}")]
    MissingRule {
        name: String,
        reference: String,
        file: PathBuf,
    },
    #[error("{0} in {1}")]
    BadEscape(unescape_zero_copy::Error, PathBuf),
}

impl From<mdbook_driver::errors::Error> for Error {
    fn from(err: mdbook_driver::errors::Error) -> Self {
        Self::MDBook(err)
    }
}

#[derive(Default)]
struct Session {
    interner: RwLock<Interner>,
    rules: RwLock<HashMap<Symbol, PathBuf>>,
    errors: RwLock<Vec<Error>>,
}

impl Session {
    pub fn ok<T, E>(&self, res: Result<T, E>) -> Option<T>
    where
        Error: From<E>,
    {
        match res {
            Ok(ok) => Some(ok),
            Err(err) => {
                self.errors.write().unwrap().push(err.into());
                None
            }
        }
    }

    pub fn ok_or_exit<T, E>(&self, res: Result<T, E>) -> T
    where
        Error: From<E>,
    {
        self.ok(res).unwrap_or_else(|| {
            self.print_errors();
            process::exit(1);
        })
    }

    pub fn print_errors(&self) -> bool {
        let errors = self.errors.read().unwrap();
        for err in errors.iter() {
            eprintln!("{err}");
        }
        !errors.is_empty()
    }
}

fn resolve_link(
    session: &Session,
    from_path: impl AsRef<Path>,
    from: Symbol,
    to: Symbol,
) -> Option<String> {
    let name = session.interner.read().unwrap().get(to).to_string();
    let rules = session.rules.read().unwrap();
    let to_path = match rules.get(&to) {
        Some(path) => path,
        None => {
            session.errors.write().unwrap().push(Error::MissingRule {
                name,
                reference: session.interner.read().unwrap().get(from).to_string(),
                file: from_path.as_ref().to_path_buf(),
            });
            return None;
        }
    };
    Some(format!(
        "{}#{}",
        diff_paths(to_path, from_path.as_ref().parent().unwrap())
            .unwrap()
            .with_extension("html")
            .display(),
        name.to_lowercase(),
    ))
}

async fn parse_file(path: PathBuf, session: Arc<Session>) -> Result<GrammarFile, Error> {
    let src = fs::read_to_string(&path)
        .await
        .map_err(|e| Error::Io(e, path.clone()))?;
    let grammar = GrammarParser::new()
        .parse(&session, &path, &src)
        .map_err(|e| {
            Error::Parse(
                e.map_token(|t| t.1.to_string())
                    .map_error(|e| e.to_string()),
                path.clone(),
            )
        })?;
    let mut errors = vec![];
    let mut rules = session.rules.write().unwrap();
    for rule in &grammar.rules {
        if let Some(first) = rules.get(&rule.name) {
            errors.push(Error::DuplicateRule {
                name: session.interner.read().unwrap().get(rule.name).to_string(),
                first: first.clone(),
                second: (path != *first).then(|| path.clone()),
            });
        } else {
            rules.insert(rule.name, path.clone());
        }
    }
    session.errors.write().unwrap().extend(errors);
    Ok(GrammarFile { grammar, path })
}

#[tokio::main]
async fn main() {
    let mut set = JoinSet::new();
    let session = Arc::new(Session::default());

    for entry in walkdir::WalkDir::new(SYNTAX_SRC_DIR)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|f| {
            f.file_type().is_file() && f.path().extension().is_some_and(|ext| ext == "grammar")
        })
    {
        let session = session.clone();
        set.spawn(async move {
            session.ok(parse_file(entry.path().to_path_buf(), session.clone()).await)
        });
    }

    let mut files = vec![];
    while let Some(res) = set.join_next().await {
        let Some(file) = res.unwrap() else {
            continue;
        };
        files.push(file);
    }

    let session = Arc::into_inner(session).expect("session still borrowed");
    let mut md = session.ok_or_exit(MDBook::load(SYNTAX_DIR));
    let out = md.build_dir_for("html");

    let mut rendered: HashMap<_, _> = files
        .into_iter()
        .map(|file| {
            let rel = file
                .path
                .strip_prefix(SYNTAX_SRC_DIR)
                .expect("walkdir entries are children of root")
                .to_path_buf();
            (rel, render(file.grammar, &session, &file.path))
        })
        .collect();
    let grammar_paths: Vec<_> = rendered.keys().cloned().collect();

    md.book.for_each_chapter_mut(|ch| {
        if let Some(rendered) = ch.source_path.as_ref().and_then(|src| rendered.remove(src)) {
            ch.content = rendered;
        }
    });

    for (path, _) in rendered {
        session
            .errors
            .write()
            .unwrap()
            .push(Error::UnusedGrammar(path));
    }
    session.ok_or_exit(md.build());

    stream::iter(grammar_paths)
        .map(|rel| fs::remove_file(out.join(rel)))
        .buffer_unordered(32)
        .collect::<Vec<_>>()
        .await;

    if session.print_errors() {
        process::exit(1);
    }
}
