use crossterm::{event::{self, Event, KeyCode, KeyEvent, KeyEventKind}, style::Stylize};
use ratatui::{
    Frame, buffer::Buffer, layout::{Constraint, Layout, Rect}, style::{Style, Styled}, text::{Line, Span, Text}, widgets::{Block, BorderType, Borders, Paragraph, Widget, Wrap},
};


#[derive(Debug)]
pub struct ItemCard {
    pub count: u8,
    pub letter: String,
    pub replace: String,
}

impl ItemCard {
    pub fn new(count: u8, letter: &str, replace: &str) -> Self {
        Self {
            count,
            letter: letter.into(),
            replace: replace.into()
        }
    }
}

impl Widget for &mut ItemCard {
    fn render(self, area: Rect, buf: &mut Buffer)
    where Self: Sized {

        let block = Block::default().border_type(BorderType::Rounded).borders(Borders::ALL);
        let inner = block.inner(area);
        
        block.render(area, buf);
        format!("{} - {} - {}", &self.count, &self.letter, &self.replace).render(inner, buf);
    }
}