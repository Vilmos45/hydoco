#[derive(Debug, Default)]
pub struct App {
    pub should_quit: bool,
    pub tab: u8,
    pub popup: u8,
}

impl App {
    pub fn new() -> Self {
        Self::default()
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