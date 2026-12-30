use ratatui::{
    Frame,
    layout::{Alignment, Rect, Layout, Direction, Constraint},
    style::{Color, Style, Modifier},
    widgets::{Block, List, ScrollbarState, Scrollbar, ScrollbarOrientation},
    text::{Line, Span},
};
use crate::{render::app::App, utils::types::Keybind};


pub fn keybinds_page(frame: &mut Frame<'_>, area: &Rect, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(*area);

    let list: List<'_> = List::new(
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
        ).style(Color::White)
        .highlight_style(Modifier::REVERSED)
        .highlight_symbol("> ")
        .block(
            Block::bordered()
            .title(format!(" {} keybinds found ", app.keybinds.len()))
            .title_bottom(
                Line::from(
                    " If unsure which key is which, use 'wev' "
                )
                .alignment(Alignment::Center)
        ));

    frame.render_stateful_widget(list, chunks[0],  &mut app.keybinds_tab.lists);

    let mut scrollbar_state: ScrollbarState = ScrollbarState::new(app.keybinds.len())
        .position(
            app.keybinds_tab.lists.offset()
        )
        .viewport_content_length(
            area.height.saturating_sub(2) as usize
        );

    let scrollbar: Scrollbar<'_> = Scrollbar::new(
        ScrollbarOrientation::VerticalRight
    );

    frame.render_stateful_widget(
        scrollbar,
        *area,
        &mut scrollbar_state,
    );
}