use ratatui::{
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind, MouseButton},
    prelude::{Rect, Position},
};
use crate::render::app::App;
use crate::utils::basic::backup;

pub fn key_event(app: &mut App, key_e: KeyEvent) {
    app.popup = 0;
    match key_e.code {
        KeyCode::Esc | KeyCode::Char('q') => app.quit(),
        KeyCode::Char('c') | KeyCode::Char('C') if key_e.modifiers == KeyModifiers::CONTROL => app.quit(),
        KeyCode::Right | KeyCode::Char('\t') => app.next_tab(),
        KeyCode::Left => app.previous_tab(),
        KeyCode::Char('s') | KeyCode::Char('S') if key_e.modifiers == KeyModifiers::CONTROL => {
            if backup().is_err(){
                app.popup = 2;
            }
        },
        KeyCode::Down | KeyCode::Char('k') => {
            match app.tab {
                0 => {
                    match app.selected {
                        0 => app.main_tab.files.scroll.scroll_down(),
                        1 => app.main_tab.status.scroll.scroll_down(),
                        _ => app.main_tab.backup.scroll.scroll_down(),
                    }
                }
                1 => {
                    //app.keybinds_tab.scroll.scroll_down();
                    app.keybinds_tab.lists.select_next();
                }
                _ => {}
            }
        },
        KeyCode::Up | KeyCode::Char('j') => {
            match app.tab {
                0 => {
                    match app.selected {
                        0 => app.main_tab.files.scroll.scroll_up(),
                        1 => app.main_tab.status.scroll.scroll_up(),
                        _ => app.main_tab.backup.scroll.scroll_up(),
                    }
                }
                1 => app.keybinds_tab.lists.select_previous(),
                _ => {}
            }
        },
        _ => (),
    };
}

pub fn mouse_event(app: &mut App, mouse: MouseEvent){
        match mouse.kind {
        MouseEventKind::Moved => {
            let pos: Position = (mouse.column, mouse.row).into();
            match app.tab {
                0 => {
                    app.selected = if app.main_tab.files.rect.contains(pos) {
                        0
                    } else if app.main_tab.status.rect.contains(pos) {
                        1
                    } else if app.main_tab.backup.rect.contains(pos) {
                        2
                    } else {
                        255
                    };
                }
                _ => {}
            }
        },
        MouseEventKind::Down(MouseButton::Left) => {
            app.popup = 0;

            if mouse.row == app.header.first().map_or(0, |r: &Rect| r.y) {
                if let Some(index) = app.header.iter().position(|rect: &Rect| {
                    rect.contains((mouse.column, mouse.row).into())
                }) {
                    app.tab = index as u8;
                }
            }
        },
        MouseEventKind::ScrollDown => {
            match app.tab {
                0 => {
                    match app.selected {
                        0 => app.main_tab.files.scroll.scroll_down(),
                        1 => app.main_tab.status.scroll.scroll_down(),
                        _ => app.main_tab.backup.scroll.scroll_down(),
                    }
                }
                1 => app.keybinds_tab.lists.select_next(),
                _ => {}
            }
        }

        MouseEventKind::ScrollUp => {
            match app.tab {
                0 => {
                    match app.selected {
                        0 => app.main_tab.files.scroll.scroll_up(),
                        1 => app.main_tab.status.scroll.scroll_up(),
                        _ => app.main_tab.backup.scroll.scroll_up(),
                    }
                }
                1 => app.keybinds_tab.lists.select_previous(),
                _ => {}
            }
        }
        _ => (),
    }
}