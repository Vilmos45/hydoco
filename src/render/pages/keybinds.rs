use ratatui::{
    Frame,
    layout::{Alignment, Rect, Layout, Constraint, Direction},
    style::{Color, Style, Modifier},
    widgets::{Block, List, ScrollbarState, Scrollbar, ScrollbarOrientation},
    text::{Line, Span},
};
use crate::{render::app::App, utils::types::Keybind};
use ratatui_textarea::TextArea;


fn render_editor(frame: &mut Frame<'_>, area: &Rect, app: &mut App) {
    if let Some(selected) = app.keybinds_tab.lists.selected() {
        let bind: &Keybind = &app.keybinds[selected];
        app.keybinds_tab.textarea = TextArea::new(vec![
            format!("Key: {}", bind.key),
            format!("Callback: {}", bind.callback),
            format!("Description: {}", bind.description.clone().unwrap_or_default()),
            format!("File: {}", bind.file.to_string_lossy()),
            format!("Line Number: {}", bind.line_number),
        ]);
    }

    let block: Block<'_> = Block::bordered()
        .title(" Keybind Editor ")
        .title_alignment(Alignment::Center);

    frame.render_widget(&block, *area);
    frame.render_widget(&app.keybinds_tab.textarea, block.inner(*area));
}

pub fn keybinds_page(frame: &mut Frame<'_>, area: &Rect, app: &mut App) {
    let list: List<'_> = List::new(
        app.keybinds.iter().map(|bind: &Keybind| {
            Line::from(vec![
                Span::raw(
                    if bind.modified{
                        "  *"
                    }else{
                        "   "
                    }
                ),
                Span::styled(
                    bind.key.to_string(),
                    Style::default().fg(Color::Green),
                ),
                Span::raw(format!(" → {} ", bind.callback)),
                Span::styled(
                    format!(
                        "[{}:{}]",
                        bind.file.file_name().unwrap_or_default().to_string_lossy(),
                        bind.line_number
                    ),
                    Style::default().fg(Color::DarkGray),
                ),
            ])
        })
        ).style(Color::White)
        .highlight_style(Modifier::REVERSED)
        .highlight_symbol(">")
        .block(
            Block::bordered()
            .title(format!(" {} keybinds found ", app.keybinds.len()))
            .title_bottom(
                Line::from(" If unsure which key is which, use 'wev' ")
                .alignment(Alignment::Center))
        );

    let mut scrollbar_state: ScrollbarState = ScrollbarState::new(app.keybinds.len())
        .position(app.keybinds_tab.lists.offset())
        .viewport_content_length(area.height.saturating_sub(2) as usize);

    let scrollbar: Scrollbar<'_> = Scrollbar::new(ScrollbarOrientation::VerticalRight);

    if app.keybinds_tab.is_editing {
        let columns: std::rc::Rc<[Rect]> = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(65),
                Constraint::Percentage(35),
            ])
            .split(*area);

        frame.render_stateful_widget(list, columns[0],  &mut app.keybinds_tab.lists);

        frame.render_stateful_widget(
            scrollbar,
            columns[0],
            &mut scrollbar_state,
        );

        render_editor(frame, &columns[1], app);
    }else{
        frame.render_stateful_widget(list, *area,  &mut app.keybinds_tab.lists);

        frame.render_stateful_widget(
            scrollbar,
            *area,
            &mut scrollbar_state,
        );
    }
}