pub mod widgets;
pub mod component;
pub mod processable;

use std::{collections::HashMap, default, fmt::Debug, io, time::Duration};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame, layout::{Constraint, Layout, Rect}, style::{Style}, text::{Line, Span, Text}, widgets::{Block, BorderType, Borders, Paragraph, Widget, Wrap},
};

use widgets::{
    table::{TableModel, TableViewModel},
    item_card::ItemCard,
    lower_input::{LowerInputMessage, LowerInputModel, LowerInputViewModel}
};

use crate::component::Component;
use crate::processable::Processable;


#[derive(Default, Debug, PartialEq)]
pub enum AppFocus {
    Cards,
    #[default]
    Input,
}

#[derive(Debug, Default)]
pub struct AppModel {
    exit: bool,
    focus: AppFocus,
    cards: TableModel,
    lower_input: LowerInputModel,
}

pub enum AppMessage {
    Focus(AppFocus),
    Input(Option<LowerInputMessage>),
    Quit,
}

fn main() -> io::Result<()> {
    ratatui::run(
        |terminal| AppModel::default().run(terminal)
    )?;

    Ok(())
}

impl AppModel {

    fn construct_info(&self) -> Paragraph<'static> {
        if self.focus == AppFocus::Cards {
            return Paragraph::new(Text::from(Line::from(vec![
                Span::styled("n", Style::default().bold()),
                Span::raw(" - новая таблица (если ещё нет); "),
                Span::styled("s", Style::default().bold()),
                Span::raw(" - поиск по таблице (если есть); "),
                Span::styled("q", Style::default().bold()),
                Span::raw(" - выйти; ")])))
            .block(
                Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
            )
            .wrap(Wrap {trim:false});
        } else {
            return Paragraph::new(Text::from(Line::from(vec![
                Span::styled("Вводите", Style::default().bold()),
                Span::raw(" текст для поиска; "),
                Span::styled("Enter ", Style::default().bold()),
                Span::raw(" - поиск по таблице (если есть); "),
                Span::styled("Tab", Style::default().bold()),
                Span::raw(" - сменить фокус; ")])))
            .block(
                Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
            )
            .wrap(Wrap {trim:false});
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        let items: Vec<ItemCard> = vec![
            ItemCard::new(0, "A", "A"),
            ItemCard::new(1, "B", "B"),
            ItemCard::new(2, "C", "C"),
        ];

        self.cards.cards = items; 

        while !self.exit {
            let mut app = &mut *self;

            terminal.draw(|frame|
                app.view(frame, frame.area())
            )?;
        
            self.handle_events()?;
        }
        
        Ok(())
    }

    fn update(&mut self, message: AppMessage) {
        match message {
            AppMessage::Focus(focus) => {
                self.focus = focus
            }
            AppMessage::Quit => {
                self.exit = true
            }
            AppMessage::Input(input) => {
                if let Some(value) = input {
                    self.lower_input.update(value);
                } 
            }
        }
    }

    // fn show(&mut self, t: &mut DefaultTerminal) -> io::Result<()> {
    //     t.draw(|frame| 
    //         frame.render_widget(self, frame.area())
    //     )?;
    //     Ok(())
    // }

    fn handle_events(&mut self) -> io::Result<()> {
        let timeout = Duration::from_secs_f64(1.0 / 60.0);
        if !event::poll(timeout)? {
            return Ok(())
        }
        if let Event::Key(key) = event::read()? {
            let message = self.parse_key_event(key);

            if message.is_some() {
                self.update(message.unwrap());
            }
        }
        Ok(())
    }

    fn parse_key_event(&self, event: KeyEvent) -> Option<AppMessage> {
        if event.modifiers == KeyModifiers::CONTROL && event.code.is_char('c') {
            return Some(AppMessage::Quit)
        }

        return match &event.code {
            KeyCode::Esc => {
                Some(AppMessage::Quit)
            }
            KeyCode::Tab => {
                Some(AppMessage::Focus(match self.focus {
                        AppFocus::Cards => AppFocus::Input,
                        AppFocus::Input => AppFocus::Cards
                    })
                )
            }
            _ => match self.focus {
                AppFocus::Input => {
                    let msg = self.lower_input.parse_key_event(event);
                    return Some(AppMessage::Input(msg))
                },
                AppFocus::Cards => None //TODO!
            } 
        };
    }
}

impl Component for &mut AppModel {
    fn view(&mut self, frame: &mut Frame<'_>, area: Rect) {
        let constraints = vec![
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(3)
        ];
        let [
            info_rect, 
            window_rect, 
            input_field_rect
        ] = area.layout(&Layout::vertical(constraints));
        
        let info = self.construct_info();
        let mut table_view = TableViewModel::new(&mut self.cards, self.focus == AppFocus::Cards);
        let mut input_view = LowerInputViewModel::new(&self.lower_input, self.focus == AppFocus::Input);
        
        info.render(info_rect, frame.buffer_mut());
        table_view.view(frame, window_rect);
        input_view.view(frame, input_field_rect);
    }
}