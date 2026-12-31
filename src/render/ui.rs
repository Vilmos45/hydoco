use ratatui::{
    Frame,
    layout::Alignment,
    prelude::{Rect, Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, BorderType, Paragraph, Tabs, Borders},
};
use crate::render::{
    app::App,
    pages::{
        home::main_page,
        keybinds::keybinds_page,
    },
    popup::render_popup,
};
use crate::utils::basic::calculate_tab_areas;

pub fn render(app: &mut App, frame: &mut Frame) {
    let area = frame.area();

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .split(area);

    render_title(frame, layout[0]);
    render_tabs(frame, layout[1], app);

    render_content(frame, layout[2], app);

    render_popup(frame, &layout[2], app.popup.clone());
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

fn render_tabs(frame: &mut Frame, area: Rect, app: &mut App) {
    app.header = calculate_tab_areas(area);
    let tabs: Tabs<'_> = Tabs::new(vec![
        "Main",
        "Keybinds",
        "Animations",
        "Windows",
        "Input",
        "Laptop",
    ])
    .select(app.tab as usize)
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
pub fn render_content(frame: &mut Frame, area: Rect, app: &mut App) {
    match app.tab {
        0 => main_page(frame, &area, app),
        1 => keybinds_page(frame, &area, app),
        2 => animations_page(frame, area),
        3 => windows_page(frame, area),
        4 => input_page(frame, area),
        5 => laptop_page(frame, area),
        _ => unreachable!(),
    };
}

pub fn animations_page(frame: &mut Frame<'_>, area: Rect) {
    let paragraph: Paragraph<'_> = Paragraph::new("Animations settings go here.")
        .alignment(Alignment::Center)
        .block(Block::bordered());
    frame.render_widget(paragraph, area);
}

pub fn windows_page(frame: &mut Frame<'_>, area: Rect) {
    let paragraph: Paragraph<'_> = Paragraph::new("Windows settings go here.")
        .alignment(Alignment::Center)
        .block(Block::bordered());
    frame.render_widget(paragraph, area);
}

pub fn input_page(frame: &mut Frame<'_>, area: Rect) {
    let paragraph: Paragraph<'_> = Paragraph::new("Input settings go here.")
        .alignment(Alignment::Center)
        .block(Block::bordered());
    frame.render_widget(paragraph, area);
}

pub fn laptop_page(frame: &mut Frame<'_>, area: Rect) {
    let paragraph: Paragraph<'_> = Paragraph::new("Laptop settings go here.")
        .alignment(Alignment::Center)
        .block(Block::bordered());
    frame.render_widget(paragraph, area);
}