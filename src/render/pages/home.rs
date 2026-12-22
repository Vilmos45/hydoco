use ratatui::{
    Frame, layout::Alignment, prelude::*, style::{Color, Style}, widgets::{Block, Paragraph},
};
use std::path::PathBuf;

fn get_hyprland_config() -> Option<PathBuf> {
    let config_dir: PathBuf = dirs::config_dir()?;
    Some(config_dir.join("hypr").join("hyprland.lua"))
}

fn render_system_status (frame: &mut Frame, area: Rect) {
    let mut lines: Vec<Line> = Vec::new();

    lines.push(Line::from("Press 'Esc', 'Ctrl-C' or 'q' to quit.").alignment(Alignment::Center));
    lines.push(Line::from("Press 'TAB' to switch between widgets.").alignment(Alignment::Center));

    lines.push(Line::from(""));
    let programs: [&str; 6] = ["hyprland", "waybar", "rofi", "wofi", "hyprlock", "wallust"];
    for program in programs {
        let installed: bool = which::which(program).is_ok();

        let status: Span<'_> = if installed {
            Span::styled(
                "Installed",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            )
        } else {
            Span::styled(
                "Not found",
                Style::default()
                    .fg(Color::Red)
                    .add_modifier(Modifier::BOLD),
            )
        };

        lines.push(Line::from(vec![Span::raw(format!("{program}: ")), status,]));
    }

    lines.push(Line::from(""));
    if let Some(config) = get_hyprland_config() {
        if config.is_file() {
            lines.push(Line::from(vec![
                Span::raw("Hyprland config: "),
                Span::styled(
                    config.display().to_string(),
                    Style::default().fg(Color::Green),
                ),
            ]));
        } else {
            lines.push(Line::from(
                Span::styled(
                    "Hyprland config not found!",
                    Style::default().fg(Color::Red),
                )
            ));
        }
    }
    let paragraph: Paragraph<'_> = Paragraph::new(Text::from(lines))
        .block(
            Block::bordered()
            .title(" System status ")
        );

    frame.render_widget(paragraph, area);
}

fn render_backup(frame: &mut Frame, area: Rect) {
    let mut lines: Vec<Line<'_>> = Vec::new();
    lines.push(Line::from("Press ctrl + 'S' to backup your config files").alignment(Alignment::Center));
    lines.push(Line::from("Backup files:"));

    let hypr_dir: Option<PathBuf> = dirs::config_dir()
        .map(|path| path.join("hypr"));

    if let Some(path) = hypr_dir {
        if path.is_dir() {
            match std::fs::read_dir(&path) {
                Ok(entries) => {
                    for entry in entries.flatten() {
                        let name: String = entry.file_name()
                            .to_string_lossy()
                            .into_owned();

                        if !name.ends_with(".bak") || !entry.path().is_dir() {
                            continue;
                        }

                        lines.push(Line::from(name));
                    }
                }
                Err(e) => {
                    lines.push(Line::from(
                        Span::styled(
                            format!("Error: {e}"),
                            Style::default().fg(Color::Red),
                        )
                    ));
                }
            }
        } else {
            lines.push(Line::from("Hyprland directory not found"));
        }
    }

    let paragraph: Paragraph<'_> = Paragraph::new(Text::from(lines))
        .block(
            Block::bordered()
            .title(" Backup ")
    );

    frame.render_widget(paragraph, area);
}

fn render_hyprland_files(frame: &mut Frame, area: Rect) {
    let mut lines: Vec<Line<'_>> = Vec::new();

    let hypr_dir: Option<PathBuf> = dirs::config_dir()
        .map(|path| path.join("hypr"));

    let mut title: String = String::from(" Config not found! ");

    if let Some(path) = hypr_dir {
        if path.is_dir() {
            title = String::from(" ".to_string() + &path.to_string_lossy() + " ");
            match std::fs::read_dir(&path) {
                Ok(entries) => {
                    for entry in entries.flatten() {
                        let name: String = entry.file_name()
                            .to_string_lossy()
                            .into_owned();

                        let style: Style = if entry.path().is_dir() {
                            Style::default().fg(Color::Cyan)
                        } else {
                            Style::default().fg(Color::Green)
                        };

                        lines.push(Line::from(
                            Span::styled(name, style)
                        ));
                    }
                }
                Err(e) => {
                    lines.push(Line::from(
                        Span::styled(
                            format!("Error: {e}"),
                            Style::default().fg(Color::Red),
                        )
                    ));
                }
            }
        } else {
            lines.push(Line::from("Hyprland directory not found"));
        }
    }

    let paragraph: Paragraph<'_> = Paragraph::new(Text::from(lines))
        .block(
            Block::bordered()
            .title(title)
    );

    frame.render_widget(paragraph, area);
}

pub fn main_page(frame: &mut Frame<'_>, area: Rect) {
    let columns: std::rc::Rc<[Rect]> = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(55),
            Constraint::Percentage(45),
        ])
        .split(area);


    let first: std::rc::Rc<[Rect]> = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(60),
            Constraint::Percentage(40),
        ])
        .split(columns[0]);


    render_system_status(frame, first[0]);
    render_backup(frame, first[1]);
    render_hyprland_files(frame, columns[1]);
}