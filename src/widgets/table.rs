use crossterm::event::{self, Event, KeyCode::{self, Modifier}, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    Frame, layout::{Constraint, Flex, Layout, Rect}, style::{Color, Style }, text::{Text}, widgets::{Block, BorderType, Borders, Widget},
};

use crate::{component::Component, widgets::item_card::ItemCard};
use crate::processable::Processable;

#[derive(Debug, Default)]
pub struct TableModel {
    pub cards: Vec<ItemCard>,
    pub card_focus: Option<usize>,
    pub status: DataStatus 
}

pub struct TableViewModel <'a> {
    model: &'a mut TableModel,
    is_focus: bool
}

#[derive(Debug, Default)]
pub enum DataStatus {
    #[default]
    NotLoaded,
    Pending,
    Loaded,
    Error
}

pub enum TableMessage {
    NewTable,
    SaveTable,
    DeleteTable,
    LeftSelection,
    RightSelection,
}

impl TableModel {
    pub fn new(cards: Vec<ItemCard>) -> Self {
        Self {
            cards,
            card_focus: None,
            ..Default::default()
        }
    }
}

impl Processable for TableModel {
    type Message = TableMessage;

    fn update(&mut self, message: Self::Message) {
       match message {
        TableMessage::DeleteTable => {

        }
        TableMessage::NewTable => {

        }
        TableMessage::SaveTable => {

        }
        TableMessage::LeftSelection => {
            if self.cards.len() > 0 && self.card_focus.is_none() {
                self.card_focus = Some(0);
                return 
            }
            if self.card_focus.unwrap_or(0) > 0 {
                self.card_focus.map(|x| x-1);
                return
            }
        }
        TableMessage::RightSelection => {
            if self.cards.len() > 0 && self.card_focus.is_none() {
                self.card_focus = Some(0);
                return 
            }
            if self.card_focus.unwrap_or(0) < self.cards.len() {
                self.card_focus.map(|x| x+1);
                return
            }            
        }
       } 
    }

    fn parse_key_event(&self, event: KeyEvent) -> Option<Self::Message> {
        let code = &event.code;
        if event.modifiers == KeyModifiers::CONTROL {
            if KeyCode::Char('d') == *code {
                return Some(TableMessage::DeleteTable)
            } 
            if KeyCode::Char('n') == *code {
                return Some(TableMessage::NewTable)
            }
        } 
        if event.modifiers == KeyModifiers::NONE {
            match code {
                KeyCode::Delete => return Some(TableMessage::DeleteTable),
                KeyCode::Left => return Some(TableMessage::LeftSelection),
                KeyCode::Right => return Some(TableMessage::RightSelection),
                _ => return None
            }
        }
        None
    }
}

impl <'a> TableViewModel <'a> {
    pub fn new(table_model: &'a mut TableModel, is_focus: bool) -> Self {
        Self {
            model: table_model,
            is_focus
        }
    }
}

impl Component for TableViewModel<'_> {
    fn view(&mut self, frame: &mut Frame<'_>, area: Rect) {
        let buf = frame.buffer_mut();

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