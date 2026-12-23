use ratatui::{
    Frame,
    layout::Alignment,
    prelude::*,
    //style::{Color, Style},
    widgets::{Block, Paragraph, Clear},
};
fn popup_paragraph( frame: &mut Frame, area: &Rect, paragraph: Paragraph<'_>, width: u16, height: u16){
    let centered_area = area.centered(Constraint::Percentage(width), Constraint::Percentage(height));
    frame.render_widget(Clear, centered_area);
    frame.render_widget(paragraph.block(Block::bordered().title("Popup")), centered_area);
}

/// 0: nothing
/// 1: welcome
/// 2: unsuccesful backup
pub fn render_popup(popup: &u8, frame: &mut Frame, area: &Rect){
    match popup {
        0 => {return},
        1 => {
            popup_paragraph(frame, area, Paragraph::new("Welcome to HyDoCo!\nPress 'Esc', 'Ctrl-C' or 'q' to quit.\nPress 'TAB' to switch between widgets.").alignment(Alignment::Center),45, 20);
        },
        2 => {
            popup_paragraph(frame, area, Paragraph::new("Could not backup configuration files :("), 45, 10);
        },
        _ => {return},
    }
}