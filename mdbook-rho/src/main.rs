use std::{
    collections::HashMap,
    env, io,
    path::{Path, PathBuf},
    process,
};

use lalrpop_util::lalrpop_mod;
use mdbook_driver::errors::Result;
use mdbook_preprocessor::{Preprocessor, parse_input};
use pathdiff::diff_paths;

use crate::{
    interner::{Interner, Symbol},
    preprocessor::RhoPreprocessor,
};

mod ast;
mod interner;
mod preprocessor;
mod render;

lalrpop_mod!(grammar);

#[derive(Default)]
struct Session {
    interner: Interner,
    rules: HashMap<Symbol, PathBuf>,
}

fn resolve_link(
    session: &mut Session,
    from_path: &Path,
    from: Symbol,
    to: Symbol,
) -> Option<String> {
    let name = session.interner.get(to).to_string();
    let to_path = match session.rules.get(&to) {
        Some(path) => path,
        None => {
            eprintln!(
                "error: could not find rule {name} referenced by {} in {}",
                session.interner.get(from),
                from_path.display(),
            );
            return None;
        }
    };
    Some(format!(
        "{}#{}",
        diff_paths(to_path, from_path.parent().unwrap())
            .unwrap()
            .with_extension("html")
            .display(),
        name,
    ))
}

fn main() {
    let args: Vec<_> = env::args().collect();
    let pre = RhoPreprocessor;

    if args.get(1).is_some_and(|arg| arg == "supports") {
        let renderer = args.get(2).map(String::as_str).unwrap_or("");
        if pre.supports_renderer(renderer).unwrap_or(false) {
            process::exit(0);
        } else {
            process::exit(1);
        }
    }

    if let Err(e) = run(pre) {
        eprintln!("{e}");
        process::exit(1);
    }
}

fn run(pre: impl Preprocessor) -> Result<()> {
    let (ctx, book) = parse_input(io::stdin())?;
    let book = pre.run(&ctx, book)?;
    serde_json::to_writer(io::stdout(), &book)?;
    Ok(())
}
