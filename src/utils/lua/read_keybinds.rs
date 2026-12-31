use std::{
    collections::HashMap,
    fs,
    io,
    path::{Path, PathBuf},
};
use crate::utils::types::Keybind;
use full_moon::{
    ast::{
        Ast, Field, Call, Expression, FunctionArgs, FunctionCall, Suffix, punctuated::Iter,
    },
    node::Node,
    visitors::Visitor,
};
use color_eyre::Result;

pub fn write_keybinds(binds: &mut [Keybind]) -> io::Result<usize> {
    let mut files: HashMap<PathBuf, Vec<(usize, String)>> =HashMap::new();

    for bind in binds.iter().filter(|b: &&Keybind| b.modified) {
        let mut replacement: String = format!("hl.bind({},{}", bind.key, bind.callback);
        if bind.description.is_some() {
            replacement += ",";
            replacement += &bind.description.as_ref().unwrap();
            replacement += ");";
        }

        files
            .entry(bind.file.clone())
            .or_default()
            .push((
                bind.line_number,
                replacement.clone(),
            ));
    }

    let mut saved: Vec<PathBuf> = Vec::new();
    let mut modified_count: usize = 0;

    for (path, replacements) in &files {
        let content: String = fs::read_to_string(path)?;

        let mut lines: Vec<String> = content
            .split_inclusive('\n')
            .map(String::from)
            .collect();

        for (line_number, replacement) in replacements {
            let index: usize = line_number.saturating_sub(1);

            if index >= lines.len() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("Invalid line number: {line_number}"),
                ));
            }

            let ending: &str = if lines[index].ends_with("\r\n") {
                "\r\n"
            } else if lines[index].ends_with('\n') {
                "\n"
            } else {
                ""
            };

            lines[index] = format!("{replacement}{ending}");
        }

        fs::write(path, lines.concat())?;

        saved.push(path.clone());
        modified_count += replacements.len();
    }

    Ok(modified_count)
}


#[derive(Debug)]
pub struct ParsedBind {
    pub key: String,
    pub callback: String,
    pub description: Option<String>,
    pub line_number: usize,
}

#[derive(Default)]
struct BindVisitor {
    pub binds: Vec<ParsedBind>,
}

impl Visitor for BindVisitor {
    fn visit_function_call(&mut self, call: &FunctionCall) {
        if call.prefix().to_string().trim() != "hl.bind" && call.prefix().to_string().trim() != "bind" {
            return;
        }
        let Some(Suffix::Call(Call::AnonymousCall(args))) = call.suffixes().next() else {
            return;
        };
        let FunctionArgs::Parentheses { arguments, .. } = args.as_ref() else {
            return;
        };
        let mut args: Iter<'_, Expression> = arguments.iter();

        let Some(first) = args.next() else {
            return;
        };

        let Some(second) = args.next() else {
            return;
        };

        let description: Option<String> = match args.next() {
            Some(Expression::TableConstructor(table)) => {
                table.fields().iter().find_map(|field| {
                    match field {
                        Field::NameKey { key, value, .. }
                            if key.to_string() == "description" =>
                        {
                            match &**value {
                                Expression::String(token) => {
                                    let raw: String = token.to_string();
                                    Some(raw[1..raw.len() - 1].to_string())
                                }
                                _ => None,
                            }
                        }
                        _ => None,
                    }
                })
            }
            _ => None,
        };

        let (key, callback) = if first.to_string().contains("CTRL")
            || first.to_string().contains("ALT")
            || first.to_string().contains("SHIFT")
            || first.to_string().contains("SUPER")
        {
            let Some(third) = args.next() else {
                return;
            };

            (
                format!("{} {}", first, second),
                third.to_string(),
            )
        } else {
            (
                first.to_string(),
                second.to_string(),
            )
        };

        let line_number: usize = call.start_position().expect("Could not get lua line number :(").line();

        self.binds.push(ParsedBind {
            key: key.trim().to_string(),
            callback: callback.to_string(),
            description,
            line_number,
        });
    }
}

pub fn get_lua_binds(source: &str) -> Result<Vec<ParsedBind>, String> {
    let ast: Ast = full_moon::parse(source)
        .map_err(|errors: Vec<full_moon::Error>| {
            errors.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n")
        })?;

    let mut visitor: BindVisitor = BindVisitor::default();
    visitor.visit_ast(&ast);

    Ok(visitor.binds)
}

fn parse_keybinds(path: &Path) -> io::Result<Vec<Keybind>> {
    let source: String = fs::read_to_string(path)?;
    let binds: Vec<ParsedBind> = get_lua_binds(&source).map_err(io::Error::other)?;

    let keybs: Vec<Keybind> = binds
        .into_iter()
        .map(|bind| Keybind {
            key: bind.key,
            callback: bind.callback,
            file: path.to_path_buf(),
            line_number: bind.line_number,
            description: bind.description,
            modified: false,
        })
        .collect();

    Ok(keybs)
}

pub fn get_keybinds(confs: &Vec<PathBuf>) -> Vec<Keybind> {
    let mut binds: Vec<Keybind> = Vec::new();

    for file in confs {
        match parse_keybinds(&file) {
            Ok(mut parsed) => binds.append(&mut parsed),
            Err(error) => {
                eprintln!("Failed to read {}: {error}", file.display());
            }
        }
    }
    binds
}