#[allow(unused)]

use crossterm::{event::{self, Event, KeyCode, KeyEvent, KeyEventKind}, style::Stylize};
use ratatui::{
    Frame, buffer::Buffer, layout::{Position, Rect}, style::{Color, Style, Styled}, text::{Line, Span, Text}, widgets::{Block, BorderType, Borders, Paragraph, Widget, Wrap},
};

use crate::component::Component;
use crate::processable::Processable;


#[derive(Debug, Default)]
pub struct LowerInputModel {
    text: String,
    cursor: usize,
}

pub struct LowerInputViewModel <'a> {
    model: &'a LowerInputModel,
    is_focus: bool
}

pub enum LowerInputMessage {
    Write(char),
    Backspace,
    CursorLeft,
    CursorRight,
}

impl LowerInputModel {
    pub fn new() -> Self {
        Self { text: String::new(), cursor: 0 }
    }
}


impl Processable for LowerInputModel {
    type Message = LowerInputMessage;

    fn update(&mut self, message: LowerInputMessage) {
        match message {
            LowerInputMessage::Write(c) => {
                let mut chars: Vec<char> = self.text.chars().collect();
                chars.insert(self.cursor, c);
                self.text = chars.into_iter().collect();
                self.cursor += 1;
            }
            LowerInputMessage::Backspace => {
                if self.cursor > 0 {
                    let mut chars: Vec<char> = self.text.chars().collect();
                    chars.remove(self.cursor - 1);
                    self.text = chars.into_iter().collect();
                    self.cursor -= 1;
                }
            }
            LowerInputMessage::CursorLeft => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                }
            }
            LowerInputMessage::CursorRight => {
                let max_pos = self.text.chars().count();
                if self.cursor < max_pos {
                    self.cursor += 1;
                }
            }
        }
    }

    fn parse_key_event(&self, event: KeyEvent) -> Option<LowerInputMessage> {
        let code = event.code;
        if let KeyCode::Backspace = code {
            return Some(LowerInputMessage::Backspace)
        }
        if let KeyCode::Right = code {
            return Some(LowerInputMessage::CursorRight)
        }
        if let KeyCode::Left = code {
            return Some(LowerInputMessage::CursorLeft)
        }
        if let KeyCode::Char(ch) = code {
            return Some(LowerInputMessage::Write(ch))
        }

        return None
    }
}


impl <'a> LowerInputViewModel <'a> {
    pub fn new(lower_input_model: &'a LowerInputModel, is_focus: bool) -> Self {
        Self { model: lower_input_model, is_focus: is_focus }
    }
}

impl Component for LowerInputViewModel <'_> {
    fn view(&mut self, frame: &mut Frame<'_>, area: Rect) {
        
        let block = Block::default().borders(Borders::ALL).border_type(BorderType::Rounded);
        let inner = block.inner(area);

        let input = Paragraph::new(self.model.text.as_str()).style(
            match self.is_focus {
                false => Style::default(),
                true => Style::default().fg(Color::Cyan)
            }
        ).block(block);

        frame.render_widget(&input, area);

        if self.is_focus {
            frame.set_cursor_position(Position::new(inner.x + self.model.cursor as u16, inner.y));
        }
        // input.render(area, buf);
    }
}

// impl <'a> Widget for &LowerInputViewModel<'a> {
//     fn render(self, area: Rect, buf: &mut Buffer)
//     where Self: Sized {
//         let input = Paragraph::new(self.model.text.as_str())
//             .style(
//                 match self.is_focus {
//                     false => Style::default(),
//                     true => Style::default().fg(Color::Cyan)
//                 }
//             ).block(
//                 Block::default().borders(Borders::ALL).border_type(BorderType::Rounded)
//             );

//         input.render(area, buf);
//     }
// }

