use std::path::PathBuf;

use crate::{render::pages::keybinds::get_keybinds, utils::basic::{get_configs, get_hypr_dir}};

#[derive(Debug, Clone)]
pub struct Keybind {
    pub key: String,
    pub callback: String,
    pub file: PathBuf,
    pub line_number: usize,
}


#[derive(Debug, Default)]
pub struct App {
    pub should_quit: bool,
    pub tab: u8,
    pub popup: u8,
    pub conf_files: Vec<PathBuf>,
    pub keybinds: Vec<Keybind>,
}

impl App {
    pub fn new() -> Self {
        let conf_files: Vec<PathBuf> = get_configs(&get_hypr_dir());
        let keybinds = get_keybinds(&conf_files);

        Self {
            should_quit: false,
            tab: 0,
            popup: 0,
            conf_files,
            keybinds,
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