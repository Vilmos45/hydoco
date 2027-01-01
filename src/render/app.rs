use std::path::PathBuf;
use ratatui::{layout::Rect, widgets::ListState, text::Text};
use ratatui_textarea::TextArea;

use crate::utils::{
    basic::{
        get_configs,
        get_hypr_dir
    },
    types::*,
    lua::read_keybinds::get_keybinds,
};


#[derive(Debug, Default)]
pub struct App {
    pub should_quit: bool,
    pub tab: u8,
    pub header:Vec<Rect>,
    pub popup: Option<Text<'static>>,
    pub selected: usize,
    pub conf_files: Vec<PathBuf>,
    pub keybinds: Vec<Keybind>,
    pub main_tab: MainTab,
    pub keybinds_tab: KeybindsTab,
}

impl App {
    pub fn new() -> Self {
        let conf_files: Vec<PathBuf> = get_configs(&get_hypr_dir());
        let keybinds: Vec<Keybind> = get_keybinds(&conf_files);

        Self {
            should_quit: false,
            tab: 0,
            header: Vec::new(),
            popup: None,
            selected: 0,
            conf_files,
            keybinds,
            main_tab: MainTab { status: Blck::new(), backup: Blck::new(), files: Blck::new() },
            keybinds_tab: KeybindsTab { lists: ListState::default(), is_editing: false, textarea: TextArea::default() },
        }
    }

    //pub fn tick(&self) {}//terminal tick event

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn next_tab(&mut self) {
        self.popup = None;
        self.selected = 0;
        if let Some(res) = self.tab.checked_add(1) {
            self.tab = res % 6;
        }
    }

    pub fn previous_tab(&mut self) {
        self.popup = None;
        self.selected = 0;
        if let Some(res) = self.tab.checked_sub(1) {
            self.tab = res % 6;
        }
        else if self.tab == 0 {
            self.tab = 5;
        }
    }
}