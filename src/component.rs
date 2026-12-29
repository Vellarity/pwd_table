use ratatui::{Frame, layout::Rect};


pub trait Component {
    fn view(&mut self, frame: &mut Frame<'_>, area: Rect);
}