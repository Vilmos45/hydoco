use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Style},
    widgets::{Block, Paragraph, Borders, Scrollbar, ScrollbarOrientation},
    text::{Line, Span},
};
use crate::{render::app::App, utils::types::Keybind};


pub fn keybinds_page(frame: &mut Frame<'_>, area: &Rect, app: &mut App) {
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from("If you are not sure about which key is which, use the 'wev' command in a terminal").alignment(Alignment::Center));
    lines.extend(
        app.keybinds.iter().map(|bind: &Keybind| {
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
            app.keybinds_tab.scroll.position as u16,
            0,
        ));

    frame.render_widget(paragraph, *area);

    let viewport_length: usize = area.height.saturating_sub(2) as usize;

    app.keybinds_tab.scroll.update(
        llen,
        viewport_length,
    );

    let scrollbar: Scrollbar<'_> = Scrollbar::new(ScrollbarOrientation::VerticalRight);

    let mut scrollbar_state: ratatui::widgets::ScrollbarState = app.keybinds_tab.scroll.scrollbar_state();

    frame.render_stateful_widget(
        scrollbar,
        *area,
        &mut scrollbar_state,
    );
}