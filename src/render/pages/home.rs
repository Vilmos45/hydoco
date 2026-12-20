use ratatui::{
    Frame,
    layout::Alignment,
    prelude::*,
    style::{Color, Style},
    widgets::{Block, Paragraph},
};
use std::path::PathBuf;

fn get_hyprland_config() -> Option<PathBuf> {
    let config_dir = dirs::config_dir()?;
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

fn render_hyprland_files(frame: &mut Frame, area: Rect) {
    let mut lines = Vec::new();

    let hypr_dir = dirs::config_dir()
        .map(|path| path.join("hypr"));

    if let Some(path) = hypr_dir {
        if path.is_dir() {
            match std::fs::read_dir(&path) {
                Ok(entries) => {
                    for entry in entries.flatten() {
                        let name = entry.file_name()
                            .to_string_lossy()
                            .into_owned();

                        let style = if entry.path().is_dir() {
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

    let paragraph = Paragraph::new(Text::from(lines))
        .block(
            Block::bordered()
                .title(" ~/.config/hypr/ ")
        );

    frame.render_widget(paragraph, area);
}

pub fn main_page(frame: &mut Frame<'_>, area: Rect) {
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(55),
            Constraint::Percentage(45),
        ])
        .split(area);

    render_system_status(frame, columns[0]);
    render_hyprland_files(frame, columns[1]);
}