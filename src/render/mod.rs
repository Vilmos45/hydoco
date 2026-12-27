/// Application.
pub mod app;
/// Terminal events handler.
pub mod event;
/// Widget renderer.
pub mod ui;
/// Terminal user interface.
pub mod tui;
/// Application updater.
pub mod update;
///renders popups
pub mod popup;
///pages/tabs
pub mod pages {
    ///main tab
    pub mod home;
    pub mod keybinds;
    pub mod scroll;
}
