use ratatui::{
    Frame,
    layout::Alignment,
    prelude::{Line, Span, Modifier, Rect, Text, Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState},
};
use std::{fs::DirEntry, path::PathBuf};
use crate::render::app::App;

fn get_hyprland_config() -> Option<PathBuf> {
    let config_dir: PathBuf = dirs::config_dir()?;
    Some(config_dir.join("hypr").join("hyprland.lua"))
}

fn list_files(lines: &mut Vec<Line>, param: fn(name: String, entry: DirEntry, lines: &mut Vec<Line>), recurse: bool, folder: String){
    let hypr_dir: Option<PathBuf> = dirs::config_dir()
        .map(|path| path.join(&folder));

    if let Some(path) = hypr_dir {
        if path.is_dir() {
            match std::fs::read_dir(&path) {
                Ok(entries) => {
                    for entry in entries.flatten() {
                        let name: String = entry.file_name()
                            .to_string_lossy()
                            .into_owned();
                        if recurse && entry.path().is_dir(){
                            list_files(lines, param, recurse, String::from(&folder) + &"/" + &name);
                        }

                        param(name.clone(), entry, lines);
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
}

fn render_system_status(frame: &mut Frame, area: Rect, app: &mut App) {
    let mut lines: Vec<Line> = Vec::new();

    let programs: [&str; 7] = ["hyprland", "waybar", "rofi", "wofi", "hyprlock", "wallust", "sddm",];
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
                if app.conf_files.len() > 0{
                    Span::raw(format!(" ({} other config files found)", app.conf_files.len() - 1))
                }else{
                    Span::raw(" (no other config found)")
                },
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
    lines.extend(
        app.conf_files.iter().map(|conf: &PathBuf| {
            Line::from("   ".to_string() + conf.clone().file_name().unwrap().to_str().unwrap())//this looks awful
        })
    );

    let content_length: usize = lines.len();
    let viewport_length: usize = area.height.saturating_sub(2) as usize;

    let paragraph: Paragraph<'_> = Paragraph::new(Text::from(lines))
        .block(
            Block::bordered()
                .title(" System status ")
        )
        .scroll((
            if content_length > viewport_length {
                app.main_tab.status.scroll.position as u16
            } else {
                0
            },
            0,
        ));

    frame.render_widget(paragraph, area);

    if content_length > viewport_length {
        app.main_tab.status.scroll.update(
            content_length,
            viewport_length,
        );

        let scrollbar: Scrollbar<'_> = Scrollbar::new(ScrollbarOrientation::VerticalRight);

        let mut scrollbar_state: ScrollbarState = app.main_tab.status.scroll.scrollbar_state();

        frame.render_stateful_widget(
            scrollbar,
            area,
            &mut scrollbar_state,
        );
    }
}

fn render_backup(frame: &mut Frame, area: Rect, app: &mut App) {
    let mut lines: Vec<Line<'_>> = Vec::new();
    lines.push(Line::from("Press ctrl + 'S' to backup your config files").alignment(Alignment::Center));
    lines.push(Line::from("Backup files:"));

    fn bak_mng(name: String, entry: DirEntry, lines: &mut Vec<Line>) {
        if name.ends_with(".bak") && entry.path().is_dir(){
            lines.push(Line::from("     ".to_string() + &name));
        }
    }
    list_files(&mut lines, bak_mng, false, String::from("hypr-backup"));

    let content_length: usize = lines.len();
    let viewport_length: usize = area.height.saturating_sub(2) as usize;

    let paragraph: Paragraph<'_> = Paragraph::new(Text::from(lines))
        .block(
            Block::bordered().title(" Backups ")
        )
        .scroll((
            if content_length > viewport_length {
                app.main_tab.backup.scroll.position as u16
            } else {
                0
            },
            0,
        ));

    frame.render_widget(paragraph, area);

    if content_length > viewport_length {
        app.main_tab.backup.scroll.update(content_length, viewport_length);

        let scrollbar: Scrollbar<'_> = Scrollbar::new(ScrollbarOrientation::VerticalRight);
        let mut scrollbar_state: ScrollbarState = app.main_tab.backup.scroll.scrollbar_state();

        frame.render_stateful_widget(scrollbar, area, &mut scrollbar_state);
    }
}

fn render_hyprland_files(frame: &mut Frame, area: Rect, app: &mut App) {
    let mut lines: Vec<Line<'_>> = Vec::new();

    fn file_mng(name: String, entry: DirEntry, lines: &mut Vec<Line>){
        let style: Style = if entry.path().is_dir() {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default().fg(Color::Green)
        };

        lines.push(Line::from(
            Span::styled(name, style)
        ));
    }
    list_files(&mut lines, file_mng, true, String::from("hypr"));

    let title: String = {
        if let Some(path) = dirs::config_dir().map(|path: PathBuf| path.join("hypr")) {
            format!(" {} ", path.to_string_lossy().into_owned())
        }else{
            String::from(" Config not found! ")
        }
    };

    let content_length: usize = lines.len();
    let viewport_length: usize = area.height.saturating_sub(2) as usize;

    let paragraph: Paragraph<'_> = Paragraph::new(Text::from(lines))
        .block(Block::bordered().title(title))
        .scroll((
            if content_length > viewport_length {
                app.main_tab.files.scroll.position as u16
            } else {
                0
            },
            0,
        ));

    frame.render_widget(paragraph, area);

    if content_length > viewport_length {
        app.main_tab.files.scroll.update(content_length, viewport_length);

        let scrollbar: Scrollbar<'_> = Scrollbar::new(ScrollbarOrientation::VerticalRight);
        let mut scrollbar_state: ScrollbarState = app.main_tab.files.scroll.scrollbar_state();

        frame.render_stateful_widget(scrollbar, area, &mut scrollbar_state);
    }
}

pub fn main_page(frame: &mut Frame<'_>, area: &Rect, app: &mut App) {
    let columns: std::rc::Rc<[Rect]> = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(55),
            Constraint::Percentage(45),
        ])
        .split(*area);


    let rows: std::rc::Rc<[Rect]> = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(67),
            Constraint::Percentage(33),
        ])
        .split(columns[0]);

    app.main_tab.status.rect = rows[0];
    app.main_tab.backup.rect = rows[1];
    app.main_tab.files.rect = columns[1];

    render_system_status(frame, rows[0], app);
    render_backup(frame, rows[1], app);
    render_hyprland_files(frame, columns[1], app);
}