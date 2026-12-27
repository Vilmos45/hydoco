use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Style},
    widgets::{Block, Paragraph, Borders, Scrollbar, ScrollbarOrientation},
    text::{Line, Span},
};
use std::{
    fs, io, path::{Path, PathBuf},
};
use crate::render::app::{App, Keybind};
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
            key: key.to_string(),
            callback: callback.to_string(),
            line_number,
        });
    }
}

pub fn get_lua_binds(source: &str) -> Result<Vec<ParsedBind>, String> {
    let ast: Ast = full_moon::parse(source)
        .map_err(|errors| {
            errors.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n")
        })?;

    let mut visitor = BindVisitor::default();

    visitor.visit_ast(&ast);

    Ok(visitor.binds)
}

fn parse_keybinds(path: &Path) -> io::Result<Vec<Keybind>> {
    let source = fs::read_to_string(path)?;

    let binds = get_lua_binds(&source)
        .map_err(io::Error::other)?;

    let keybs = binds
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

pub fn keybinds_page(frame: &mut Frame<'_>, area: &Rect, app: &mut App) {
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from("If you are not sure about which key is which, use the 'wev' command in a terminal").alignment(Alignment::Center));
    lines.extend(
        app.keybinds.iter().map(|bind| {
            Line::from(vec![
                Span::styled(
                    format!("   {} ", bind.key),
                    Style::default().fg(Color::Green),
                ),
                Span::raw(format!("→ {}", bind.callback)),
                Span::styled(
                    format!(
                        " [{}:{}]",
                        bind.file.file_name()
                            .unwrap_or_default()
                            .to_string_lossy(),
                        bind.line_number
                    ),
                    Style::default().fg(Color::DarkGray),
                ),
            ])
        })
    );
    let llen: usize = lines.len();

    let paragraph: Paragraph<'_> = Paragraph::new(lines)
        .block(Block::default().borders(Borders::ALL)
        .title(format!(" {} keybinds found ", app.keybinds.len())))
        .scroll((
            app.scroll_keybinds_tab.position as u16,
            0,
        ));

    frame.render_widget(paragraph, *area);

    let viewport_length: usize = area.height.saturating_sub(2) as usize;

    app.scroll_keybinds_tab.update(
        llen,
        viewport_length,
    );

    let scrollbar: Scrollbar<'_> = Scrollbar::new(ScrollbarOrientation::VerticalRight);

    let mut scrollbar_state: ratatui::widgets::ScrollbarState = app.scroll_keybinds_tab.scrollbar_state();

    frame.render_stateful_widget(
        scrollbar,
        *area,
        &mut scrollbar_state,
    );
}