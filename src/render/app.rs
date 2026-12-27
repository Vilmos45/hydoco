use std::path::PathBuf;

use crate::{
    render::pages::{
        keybinds::get_keybinds,
        scroll::ScrollState,
    },
    utils::basic::{
        get_configs,
        get_hypr_dir
    }};



#[derive(Debug, Clone)]
pub struct Keybind {
    pub key: String,
    pub callback: String,
    pub file: PathBuf,
    pub line_number: usize,
}

#[derive(Debug, Default)]
pub struct MainTabScroll {
    pub status_scroll: ScrollState,
    pub backup_scroll: ScrollState,
    pub files_scroll: ScrollState,
}


#[derive(Debug, Default)]
pub struct App {
    pub should_quit: bool,
    pub tab: u8,
    pub popup: u8,
    pub selected_block: u8,
    pub conf_files: Vec<PathBuf>,
    pub keybinds: Vec<Keybind>,
    pub scroll_main_tab: MainTabScroll,
    pub scroll_keybinds_tab: ScrollState,
}

impl App {
    pub fn new() -> Self {
        let conf_files: Vec<PathBuf> = get_configs(&get_hypr_dir());
        let keybinds = get_keybinds(&conf_files);

        Self {
            should_quit: false,
            tab: 0,
            popup: 0,
            selected_block: 0,
            conf_files,
            keybinds,
            scroll_main_tab: MainTabScroll {status_scroll: ScrollState::new(), backup_scroll: ScrollState::new(), files_scroll: ScrollState::new()},
            scroll_keybinds_tab: ScrollState::new(),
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