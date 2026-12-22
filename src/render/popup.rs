use ratatui::{
    Frame,
    //layout::Alignment,
    prelude::*,
    //style::{Color, Style},
    widgets::{Block, Paragraph, Clear},
};

///0: nothing
///1: unsuccesful backup
pub fn render_popup(popup: u8, frame: &mut Frame, area: Rect){
    match popup {
        0 => {return},
        1 => {
            let centered_area = area.centered(Constraint::Percentage(60), Constraint::Percentage(20));
            frame.render_widget(Clear, centered_area);
            let paragraph: Paragraph<'_> = Paragraph::new("Could not backup configuration files :(").block(Block::bordered().title("Popup"));
            frame.render_widget(paragraph, centered_area);
        }
        _ => {return},
    }
}