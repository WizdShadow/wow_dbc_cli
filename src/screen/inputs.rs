use crossterm::event::{self, Event, KeyCode, KeyEvent};
use ratatui::{Frame, layout::{Position, Rect}, text::Line, widgets::{Block, Paragraph, TableState}};
use tui_input::{backend::crossterm::EventHandler, Input, InputRequest};
use std::time::{self, Instant, Duration};
use tui_scrollview::{ScrollView, ScrollViewState};

use crate::screen::{app::Screen, table::TabelScreen};
use crate::backend::{file_check::is_file};

pub struct InputScreen{
    text: Input,
    error_text: String,
    detlain: Instant,
}

impl InputScreen {
    pub fn default() -> Self {
        Self {
            text: Input::default(),
            error_text: String::new(),
            detlain: Instant::now(),
        }
    }
    pub fn render(&mut self, frame: &mut Frame) {  
        let mut block = Block::bordered().title(Line::from("Введите путь к файлу").centered());
        if Instant::now() <= self.detlain {
            block = block.title_bottom(Line::from(self.error_text.as_str()).centered());
        }

        let par = Paragraph::new(self.text.value()).block(block);
        let rect: Rect = Rect::new(0, 0, frame.area().width, 3);
        frame.render_widget(par, rect);
        frame.set_cursor_position(Position::new(rect.x + 1 + self.text.visual_cursor() as u16, rect.y + 1));
    }
    pub fn hand_key(&mut self, key: &KeyEvent) -> Option<Screen> {
        if key.code == KeyCode::Enter{
            match is_file(self.text.value()) {
                Ok(b) => return Some(Screen::Stat(TabelScreen { 
                    byte: b,
                    tablestate: TableState::default(),
                    scrollstate: ScrollViewState::default()
                })),
                Err(e) => {
                    self.error_text = e;
                    self.detlain = Instant::now() + Duration::from_secs(3);
                    return None
                }
            }
            
        }
        self.text.handle_event(&Event::Key(*key));
        return None
    }

}