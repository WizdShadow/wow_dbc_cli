mod screen;
mod backend;

use std::time::Duration;

use crossterm::event::{self, Event, KeyEventKind};
use screen::{inputs::InputScreen, app::Screen};

fn main() -> std::io::Result<()> {
    let mut terminal = ratatui::init();
    let mut screen  = Screen::Input(InputScreen::default());
    loop {
        terminal.draw(|f|{screen.draw(f);});
        if event::poll(Duration::from_millis(100))?{
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match screen.handle_key(&key){
                        Some(new_screen) => screen = new_screen,
                        None => {}
                    }
                }
            }
        }
        
    }

    ratatui::restore();
    Ok(())
}
