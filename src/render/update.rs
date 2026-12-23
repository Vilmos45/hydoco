use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind, MouseButton};

use crate::render::app::App;

use crate::utils::basic::backup;

pub fn key_event(app: &mut App, key_e: KeyEvent) {
    match key_e.code {
        KeyCode::Esc | KeyCode::Char('q') => app.quit(),
        KeyCode::Char('c') | KeyCode::Char('C') if key_e.modifiers == KeyModifiers::CONTROL => app.quit(),
        KeyCode::Right | KeyCode::Char('\t') => app.next_tab(),
        KeyCode::Left => app.previous_tab(),
        KeyCode::Char('s') | KeyCode::Char('S') if key_e.modifiers == KeyModifiers::CONTROL => {
            if backup().is_err(){
                app.popup = 2;
            }
        }
        _ => {}
    };
}

pub fn mouse_event(app: &mut App, mouse: MouseEvent){
        match mouse.kind {
        MouseEventKind::Moved => (),
        MouseEventKind::Down(MouseButton::Left) => {
            app.popup = 0;
            if mouse.row == 1 {
                app.tab = match mouse.column{//not the best solution, works currently
                    x if x < 7 => 0,
                    x if x < 19 => 1,
                    x if x < 32 => 2,
                    x if x < 43 => 3,
                    x if x < 50 => 4,
                    _ => 5,
                };
            }
        }
        _ => (),
    }
}