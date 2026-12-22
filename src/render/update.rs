use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent};

use crate::render::app::App;

use crate::utils::basic::backup;

pub fn key_event(app: &mut App, key_e: KeyEvent) {
    match key_e.code {
        KeyCode::Esc | KeyCode::Char('q') => app.quit(),
        KeyCode::Char('c') | KeyCode::Char('C') if key_e.modifiers == KeyModifiers::CONTROL => {
            app.quit()
        }
        KeyCode::Right | KeyCode::Char('\t') => app.next_tab(),
        KeyCode::Left => app.previous_tab(),
        KeyCode::Char('s') | KeyCode::Char('S') if key_e.modifiers == KeyModifiers::CONTROL => {
            if backup().is_err(){
                app.popup = 1;
            }
        }
        _ => {}
    };
}

pub fn mouse_event(app: &mut App, mouse_e: MouseEvent){
    
}