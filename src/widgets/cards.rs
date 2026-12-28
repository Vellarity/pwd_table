use crossterm::{event::{self, Event, KeyCode, KeyEvent, KeyEventKind}, style::Stylize};
use ratatui::{
    Frame, buffer::Buffer, layout::{Constraint, Flex, Layout, Rect}, style::{Color, Style, Styled}, text::{Line, Span, Text}, widgets::{Block, BorderType, Borders, Paragraph, Widget, Wrap},
};

use crate::widgets::item_card::ItemCard;

#[derive(Debug, Default)]
pub struct CardsModel {
    pub cards: Vec<ItemCard>,
    pub card_focus: Option<usize>
}

pub struct CardsViewModel <'a> {
    model: &'a mut CardsModel,
    is_focus: bool
}

impl CardsModel {
    pub fn new(cards: Vec<ItemCard>) -> Self {
        Self {
            cards,
            card_focus: None
        }
    }
}

impl <'a> CardsViewModel <'a> {
    pub fn new(cards_model: &'a mut CardsModel, is_focus: bool) -> Self {
        Self {
            model: cards_model,
            is_focus
        }
    }
}

impl <'a> Widget for &mut CardsViewModel<'a> {
    fn render(self, area: Rect, buf: &mut Buffer)
    where Self: Sized {
        let block = Block::default()
            .borders(Borders::ALL).border_type(BorderType::Rounded).border_style(
                match self.is_focus {
                    false => Style::default(),
                    true  => Style::default().fg(Color::Cyan)
                }
            )
            .title("Таблица");
        let inner = block.inner(area);
        block.render(area, buf);
        
        if self.model.cards.len() > 0 {
            let card_w = 12;
            let card_h = 6;
            let cols = (inner.width / card_w).max(1) as usize;

            let rows: Vec<_> = self.model.cards.chunks_mut(cols).collect();
            let row_areas = Layout::vertical(vec![Constraint::Length(card_h); rows.len()]).flex(Flex::Start).split(inner);

            for (row_items, &row_area) in rows.into_iter().zip(row_areas.iter()) {
                if row_area.height < card_h {
                    break;
                }
                let col_areas = Layout::horizontal(vec![Constraint::Length(card_w); row_items.len()]).flex(Flex::Start).split(row_area);
                for (card, &card_area) in row_items.iter_mut().zip(col_areas.iter()) {
                    card.render(card_area, buf);
                }
            }
        } else {
            let text = Text::raw("Нет карточек преобразования").centered();

            let rect = inner.centered(Constraint::Fill(1), Constraint::Length(1));

            text.render(rect, buf);
        }
    }
}