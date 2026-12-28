// use crossterm::{event::{self, Event, KeyCode, KeyEvent, KeyEventKind}, style::Stylize};
// use ratatui::{
//     Frame, buffer::Buffer, layout::Rect, style::{Style, Styled}, text::{Line, Span, Text}, widgets::{Block, BorderType, Borders, Paragraph, Widget, Wrap},
// };

// pub struct InfoViewModel <'a> {
//     show: Box<&'a dyn Widget>,
// }

// impl <'a> InfoViewModel <'a> {
//     pub fn new(text: &'a str) -> Self {
//         Self {
//             text
//         }
//     }
// }

// impl <'a> Widget for InfoViewModel <'a> {
//     fn render(self, area: Rect, buf: &mut Buffer)
//     where
//         Self: Sized
//     {
//         let info = Paragraph::new(Text::from(Line::from(vec![
//             Span::styled("n", Style::default().bold()),
//             Span::raw(" - новая таблица (если ещё нет); "),
//             Span::styled("s", Style::default().bold()),
//             Span::raw(" - поиск по таблице (если есть); "),
//             Span::styled("q", Style::default().bold()),
//             Span::raw(" - выйти; "),
//         ])))
//             .block(
//                 Block::default()
//                 .borders(Borders::ALL)
//                 .border_type(BorderType::Rounded)
//             )
//             .wrap(Wrap {trim:false});
//         info.render(area, buf);
//     }
// }