//! Turns every Rust example in `docs/*.md` into code that `tests/doc_examples.rs` compiles.
//!
//! The guides show only what a reader pastes into their own files. A word after `rust` on the
//! opening fence says how the example is wrapped, and GitHub doesn't show it:
//!
//! - none: items, such as `use` lines, structs and functions, in a module of their own;
//! - `continue`: more items for the previous example's module;
//! - `statements`: statements, in a function;
//! - `async`: statements that `.await` and use `?`, in an `async` function returning
//!   `laravel::Result<()>`;
//! - `field`: fields of a `Config` literal, as in the copied config file;
//! - `stub-module`: the `mod` line that declares the copied config file.

use std::fmt::Write as _;
use std::{env, fs, io, path::Path, path::PathBuf};

struct Example {
    page: String,
    tags: Vec<String>,
    code: String,
}

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=docs");
    println!("cargo:rerun-if-changed=stubs");

    let mut pages: Vec<PathBuf> = fs::read_dir("docs")?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<_>>()?;
    pages.retain(|path| path.extension().is_some_and(|extension| extension == "md"));
    pages.sort();

    let mut examples = Vec::new();
    for page in &pages {
        examples.extend(rust_blocks(page)?);
    }

    let stub = fs::canonicalize("stubs/disposable_email.rs")?;
    let mut output = String::new();
    let mut module = None::<String>;
    for (index, example) in examples.iter().enumerate() {
        if example.tags.iter().any(|tag| tag == "continue") {
            let module = module
                .as_mut()
                .ok_or_else(|| invalid("`continue` needs an example before it"))?;
            module.push_str(&example.code);
            continue;
        }
        if let Some(previous) = module.take() {
            output.push_str(&previous);
            output.push_str("}\n\n");
        }
        let mut body = format!(
            "#[allow(dead_code, unused_imports, unused_variables, clippy::all, clippy::pedantic)]\n\
             mod {}_{index} {{\n",
            example.page
        );
        body.push_str(&wrap(example, &stub)?);
        module = Some(body);
    }
    if let Some(previous) = module {
        output.push_str(&previous);
        output.push_str("}\n");
    }

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    fs::write(out_dir.join("doc_examples.rs"), output)
}

/// The example's code inside the wrapper its tags ask for.
fn wrap(example: &Example, stub: &Path) -> io::Result<String> {
    let has = |tag: &str| example.tags.iter().any(|candidate| candidate == tag);
    let code = &example.code;
    let mut wrapped = String::new();
    if has("statements") {
        let _ = write!(wrapped, "fn example() {{\n{code}}}\n");
    } else if has("async") {
        let _ = write!(
            wrapped,
            "async fn example() -> laravel::Result<()> {{\n{code}\nOk(())\n}}\n"
        );
    } else if has("field") {
        let _ = write!(
            wrapped,
            "use std::time::Duration;\nuse erag_disposable::{{Config, DEFAULT_REMOTE_URL}};\n\
             fn list(value: &str) -> Vec<String> {{ value.split(',').map(|item| item.trim().to_owned()).collect() }}\n\
             fn example(env: &laravel::config::Env) -> Config {{\nConfig {{\n{code}..Config::from_env(env)\n}}\n}}\n"
        );
    } else if has("stub-module") {
        let path = stub.to_str().ok_or_else(|| invalid("the stub's path must be UTF-8"))?;
        let _ = write!(wrapped, "#[path = {path:?}]\n{code}");
    } else {
        wrapped.push_str(code);
    }
    Ok(wrapped)
}

/// Every fenced block in `page` whose info string starts with `rust`.
fn rust_blocks(page: &Path) -> io::Result<Vec<Example>> {
    let name = page
        .file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or_else(|| invalid("documentation file names must be UTF-8"))?
        .replace('-', "_");
    let text = fs::read_to_string(page)?;
    let mut examples = Vec::new();
    let mut current: Option<Example> = None;
    for line in text.lines() {
        match current.as_mut() {
            Some(_) if line.trim_start() == "```" => examples.extend(current.take()),
            Some(example) => {
                example.code.push_str(line);
                example.code.push('\n');
            }
            None => {
                let Some(info) = line.strip_prefix("```") else {
                    continue;
                };
                let mut words = info.split_whitespace();
                if words.next() == Some("rust") {
                    current = Some(Example {
                        page: name.clone(),
                        tags: words.map(str::to_owned).collect(),
                        code: String::new(),
                    });
                }
            }
        }
    }
    Ok(examples)
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
