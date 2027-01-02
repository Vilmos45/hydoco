use ratatui::{
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind, MouseButton},
    prelude::{Rect, Position},
    text::Text
};
use crate::render::app::App;
use crate::utils::{
    basic::backup,
    lua::read_keybinds::write_keybinds,
};

pub fn key_event(app: &mut App, key_e: KeyEvent) {
    app.popup = None;
    match key_e.code {
        KeyCode::Esc | KeyCode::Char('q') => app.quit(),
        KeyCode::Char('c') | KeyCode::Char('C') if key_e.modifiers == KeyModifiers::CONTROL => app.quit(),
        KeyCode::Right | KeyCode::Char('\t') if !app.keybinds_tab.is_editing => app.next_tab(),
        KeyCode::Left if !app.keybinds_tab.is_editing => app.previous_tab(),
        KeyCode::Char('O') if key_e.modifiers == KeyModifiers::CONTROL => {
            let res: Result<usize, std::io::Error> = write_keybinds(&mut app.keybinds);
            if res.is_ok() {
                app.popup = Some(Text::from(format!(":)\nSuccesfully rewrote {} lines!", res.unwrap())));
            }else{
                app.popup = Some(Text::from(format!(":(\nCould not write out modifications!\n{}", res.unwrap())));
            }
        },
        KeyCode::Char('s') | KeyCode::Char('S') if key_e.modifiers == KeyModifiers::CONTROL => {
            if backup(&mut app.popup).is_err(){
                app.popup = Some(Text::from("Could not backup configuration files :("));
            }
        },
        KeyCode::Down | KeyCode::Char('k') if !app.keybinds_tab.is_editing => {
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
        },
        KeyCode::Up | KeyCode::Char('j') if !app.keybinds_tab.is_editing => {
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
        KeyCode::Enter => {
            match app.tab {
                1 => app.keybinds_tab.is_editing = !app.keybinds_tab.is_editing,
                _ => {}
            }
        },
        _ => {
            match app.tab {
                1 => {
                    if app.keybinds_tab.is_editing{
                        app.keybinds_tab.textarea.as_mut().unwrap().input(key_e);
                    }
                },
                _ => {}
            }
        },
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
            app.popup = None;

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
                1 => app.keybinds_tab.lists.scroll_down_by(5),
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
                1 => app.keybinds_tab.lists.scroll_up_by(5),
                _ => {}
            }
        }
        _ => (),
    }
}