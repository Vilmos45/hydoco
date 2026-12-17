use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::render::app::App;

pub fn update(app: &mut App, key_event: KeyEvent) {
    match key_event.code {
        KeyCode::Esc | KeyCode::Char('q') => app.quit(),
        KeyCode::Char('c') | KeyCode::Char('C') if key_event.modifiers == KeyModifiers::CONTROL => {
            app.quit()
        }
        KeyCode::Right | KeyCode::Char('\t') => app.next_tab(),
        KeyCode::Left => app.previous_tab(),
        _ => {}
    };
}