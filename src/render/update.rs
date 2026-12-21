use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent};

use crate::render::app::App;

pub fn key_event(app: &mut App, key_event: KeyEvent) {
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

pub fn mouse_event(app: &mut App, key_event: MouseEvent){

}