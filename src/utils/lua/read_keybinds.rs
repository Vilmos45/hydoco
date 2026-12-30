use std::{
    fs,
    io,
    path::{Path, PathBuf},
};
use crate::utils::types::Keybind;
use full_moon::{
    ast::{
        Ast,
        Call,
        FunctionArgs,
        FunctionCall,
        Suffix,
        punctuated::Iter,
        Expression,
    },
    visitors::Visitor,
    node::Node,
};
use color_eyre::Result;

#[derive(Debug)]
pub struct ParsedBind {
    pub key: String,
    pub callback: String,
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

    let binds: Vec<ParsedBind> = get_lua_binds(&source)
        .map_err(io::Error::other)?;

    let keybs: Vec<Keybind> = binds
        .into_iter()
        .map(|bind| Keybind {
            key: bind.key,
            callback: bind.callback,
            file: path.to_path_buf(),
            line_number: bind.line_number,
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