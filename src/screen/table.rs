
use std::default;

use crossterm::event::{self, Event, KeyCode::{self, Tab}, KeyEvent};
use ratatui::{Frame, layout::{Position, Rect, Constraint, Size}, text::Line, widgets::{Block, Paragraph, Table, TableState, Row}, style::{Style}};
use tui_input::{backend::crossterm::EventHandler, Input, InputRequest};
use tui_scrollview::{ScrollView, ScrollViewState};
use crate::screen::{app::Screen, inputs::InputScreen};


pub struct TabelScreen{
    pub byte: Vec<u8>,
    pub tablestate: TableState,
    pub scrollstate: ScrollViewState
}

impl TabelScreen{
    pub fn render(&mut self, frame: &mut Frame) {
        let rows=[
            ["1asdfghjkl", "2asdfghjkl", "3asdfghjkl", "4asdfghjkl", "5asdfghjkl", "6asdfghjkl", "7asdfghjkl", "8asdfghjkl", "9asdfghjkl", "10asdfghjkl"],
            ["11", "12", "13", "14", "15", "16", "17", "18", "19", "20"]
        ];
        let widths = [
            Constraint::Percentage(10),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
        ];
        let table = Table::new(rows.map(Row::new), widths).cell_highlight_style(Style::new().reversed().yellow());
        if self.tablestate.selected_cell().is_none() {
            self.tablestate.select_first();
            self.tablestate.select_first_column();
        }
        let size = Size::new(100, 1);
        let mut view = ScrollView::new(size);
        view.render_stateful_widget(table, Rect::new(0, 0, size.width, size.height), &mut self.tablestate);
        frame.render_stateful_widget(view, frame.area(), &mut self.scrollstate);


    }
    pub fn hand_key(&mut self, key: &KeyEvent) ->Option<Screen>{
        match key.code{
            KeyCode::Char('q') => {return Some(Screen::Input(InputScreen::default()));},
            KeyCode::Up => {
                self.tablestate.select_previous();
                return None;}
            KeyCode::Down =>{
                self.tablestate.select_next();
                return None;
            }
            KeyCode::Left => {
                self.tablestate.select_previous_column();
                return None;
            }    
            KeyCode::Right => {
                self.tablestate.select_next_column();
                self.scrollstate.scroll_right();
                return None;
            }    
            _=>{return None;}
        }
    }
}