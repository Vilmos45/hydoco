use std::path::PathBuf;
use ratatui::{
    layout::Rect,
    widgets::{ScrollbarState, ListState,},
};
use ratatui_textarea::TextArea;

#[derive(Debug, Default, Clone, Copy)]
pub struct ScrollState {
    pub position: usize,
    pub content_length: usize,
    pub viewport_length: usize,
}

impl ScrollState {
    pub fn new() -> Self {
        Self {
            position: 0,
            content_length: 0,
            viewport_length: 0,
        }
    }

    pub fn update(&mut self, content_length: usize, viewport_length: usize) {
        self.content_length = content_length;
        self.viewport_length = viewport_length;
        self.position = self.position.min(
            content_length.saturating_sub(viewport_length)
        );
    }

    pub fn scroll_down(&mut self) {
        self.position = self.position.saturating_add(1).min(
            self.content_length.saturating_sub(self.viewport_length)
        );
    }

    pub fn scroll_up(&mut self) {
        self.position = self.position.saturating_sub(1);
    }

    pub fn scrollbar_state(&self) -> ScrollbarState {
        ScrollbarState::new(self.content_length)
            .position(self.position)
            .viewport_content_length(self.viewport_length)
    }
}

#[derive(Debug, Clone)]
pub struct Keybind {
    pub key: String,
    pub callback: String,
    pub description: Option<String>,
    pub file: PathBuf,
    pub line_number: usize,
    pub modified: bool,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Blck {
    pub scroll: ScrollState,
    pub rect: Rect,
}

impl Blck {
    pub fn new() -> Self{
        Self {
            scroll: ScrollState::new(),
            rect: Rect::default(),
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct MainTab {
    pub status: Blck,
    pub backup: Blck,
    pub files: Blck,
}

#[derive(Debug, Default, Clone)]
pub struct KeybindsTab {
    pub lists: ListState,
    pub is_editing: bool,
    pub textarea: Option<TextArea<'static>>,
    pub shown_selected: usize,
}
