use ratatui::widgets::ScrollbarState;


#[derive(Debug, Default)]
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