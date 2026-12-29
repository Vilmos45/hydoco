use std::path::PathBuf;
use ratatui::layout::Rect;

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
    pub popup: u8,
    pub selected_block: u8,
    pub conf_files: Vec<PathBuf>,
    pub keybinds: Vec<Keybind>,
    pub main_tab: MainTab,
    pub keybinds_tab: Tab,
}

impl App {
    pub fn new() -> Self {
        let conf_files: Vec<PathBuf> = get_configs(&get_hypr_dir());
        let keybinds: Vec<Keybind> = get_keybinds(&conf_files);

        Self {
            should_quit: false,
            tab: 0,
            header: Vec::new(),
            popup: 0,
            selected_block: 0,
            conf_files,
            keybinds,
            main_tab: MainTab { status: Tab::new(), backup: Tab::new(), files: Tab::new() },
            keybinds_tab: Tab::new(),
        }
    }

    //pub fn tick(&self) {}//terminal tick event

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn next_tab(&mut self) {
        self.popup = 0;
        if let Some(res) = self.tab.checked_add(1) {
            self.tab = res % 6;//6 tabs
        }
    }

    pub fn previous_tab(&mut self) {
        self.popup = 0;
        if let Some(res) = self.tab.checked_sub(1) {
            self.tab = res % 6;
        }
        else if self.tab == 0 {
            self.tab = 5;
        }
    }
}