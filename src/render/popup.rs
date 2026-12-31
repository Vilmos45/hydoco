use ratatui::{
    Frame,
    prelude::{Constraint::Length, Rect, Line},
    text::Text,
    widgets::{Block, Clear, Paragraph},
};

fn popup_paragraph( frame: &mut Frame, area: &Rect, paragraph: Paragraph<'_>, width: &u16, height: &u16){
    let centered_area = area.centered(Length(*width), Length(*height));
    frame.render_widget(Clear, centered_area);
    frame.render_widget(paragraph.block(Block::bordered().title(" Popup ")), centered_area);
}

pub fn render_popup(frame: &mut Frame, area: &Rect, text: Option<Text<'_>>) {
    if text.is_some(){
        let text: Text<'_> = text.unwrap();

        let width: u16 = text.lines.iter()
            .map(|line: &Line<'_>| line.width())
            .max()
            .unwrap_or(0) as u16;
        let height: u16 = text.lines.len() as u16;

        popup_paragraph(frame, area, Paragraph::new(text), &(width + 6).min(area.width), &(height + 2).min(area.height));
    }
}