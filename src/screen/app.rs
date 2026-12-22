
use crate::screen::inputs::InputScreen;
use crate::screen::table::TabelScreen;
use crossterm::event::{ KeyEvent};
use ratatui::{Frame};
pub enum Screen{
    Input(InputScreen),
    Stat(TabelScreen),
}

impl Screen{
    pub fn draw(&mut self, frame: &mut Frame){
        match self{
            Screen::Input(s)=> s.render(frame),
            Screen::Stat(s)=>s.render(frame),
        }
    }

    pub fn handle_key(&mut self, key: &KeyEvent) -> Option<Screen>{
        match self {
            Screen::Input(i)=> i.hand_key(&key),
            Screen::Stat(s)=>s.hand_key(&key),
        }
    }
}