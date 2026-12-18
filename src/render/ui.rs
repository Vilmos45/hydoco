use ratatui::{
    Frame,
    layout::Alignment,
    prelude::*,
    style::{Color, Style},
    widgets::{Block, BorderType, Paragraph, Tabs, Borders},
};
use std::rc::Rc;
use crate::render::app::App;

use std::path::{Path, PathBuf};
use std::fmt::Write;

pub fn render(app: &mut App, frame: &mut Frame) {
    let area: Rect = frame.area();

    let layout: Rc<[Rect]> = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // title
            Constraint::Length(1), // tabs
            Constraint::Min(1),    // content
        ])
        .split(area);

    render_title(frame, layout[0]);
    render_tabs(frame, layout[1], app.tab);
    render_content(frame, layout[2], app.tab);
}

fn render_title(frame: &mut Frame, area: Rect) {
    let block: Block<'_> = Block::default()
        .title(" HyDoCo - Hyprland Dots Costumizer ")
        .title_alignment(Alignment::Center)
        .borders(Borders::TOP)//need it?
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(183, 225, 183)));

    frame.render_widget(block, area);
}

fn render_tabs(frame: &mut Frame, area: Rect, tab: u8) {
    let tabs: Tabs<'_> = Tabs::new(vec![
        "Main",
        "Appearance",
        "Animations",
        "Windows",
        "Input",
        "Laptop",
    ])
    .select(tab as usize)
    .style(Style::default().fg(Color::White))
    .highlight_style(
        Style::default()
            .fg(Color::Rgb(203, 255, 203))
            .bold()
            .underlined(),
    )
    .divider("│")
    .padding(" ", " ");

    frame.render_widget(tabs, area);
}

/// Render the tab content.
pub fn render_content(frame: &mut Frame, area: Rect, tab: u8) {
    let text: String = match tab {
        0 => main_page(),
        1 => appearance_page(),
        2 => animations_page(),
        3 => windows_page(),
        4 => input_page(),
        5 => laptop_page(),
        _ => unreachable!(),
    };
    let block: Paragraph<'_> = Paragraph::new(text)
        .alignment(Alignment::Left)
        .block(Block::bordered());
    frame.render_widget(block, area);
}

pub fn main_page() ->  String {
    let mut status = String::from("Press 'Esc', 'Ctrl-C' or 'q' to quit.\n\
                                           Press 'TAB' to switch between widgets.\n");
    let programs: [&str; 6] = ["hyprland", "waybar", "rofi", "wofi", "hyprlock", "wallust"];
    for program in programs {
        write!(status, "\n{program}: ").unwrap();
        if which::which(program).is_ok() {
            status.push_str("Installed");
        } else {
            status.push_str("Not found");
        }
    }

    return status;
}

pub fn appearance_page() -> String {
    return "Appearance settings go here.".into();
}

pub fn animations_page() -> String {
    return "Animations settings go here.".into();
}

pub fn windows_page() -> String {
    return "Windows settings go here.".into();
}

pub fn input_page() -> String {
    return "Input settings go here.".into();
}

pub fn laptop_page() -> String {
    return "Laptop settings go here.".into();
}