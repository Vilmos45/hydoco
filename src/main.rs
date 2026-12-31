mod render;
mod utils;

use crate::render::{
    app::App,
    event::{Event, EventHandler},
    tui::Tui,
    update::{key_event, mouse_event},
};

use std::env;
use color_eyre::Result;
use ratatui::{backend::CrosstermBackend, Terminal, layout::Alignment, text::Text};

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let mut app: App = App::new();
    if !args.contains(&"no-welcome".to_string()) {
        app.popup = Some(Text::from("Welcome to HyDoCo!\nPress 'Esc', 'Ctrl-C' or 'q' to quit.\nPress 'TAB' to switch between widgets.").alignment(Alignment::Center));
    }

    // Initialize the terminal user interface.
    let backend: CrosstermBackend<std::io::Stderr> = CrosstermBackend::new(std::io::stderr());
    let terminal: Terminal<CrosstermBackend<std::io::Stderr>> = Terminal::new(backend)?;
    let events: EventHandler = EventHandler::new(250);
    let mut tui: Tui = Tui::new(terminal, events);
    tui.enter()?;

    // Start the main loop.
    while !app.should_quit {
        // Render the user interface.
        tui.draw(&mut app)?;
        // Handle events.
        match tui.events.next()? {
            Event::Tick => {}
            Event::Key(key_e) => key_event(&mut app, key_e),
            Event::Mouse(mouse_e) => mouse_event(&mut app, mouse_e),
            Event::Resize(/*_, _*/) => {}
        };
    }

    // Exit the user interface.
    tui.exit()?;
    Ok(())
}