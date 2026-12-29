use crossterm::event::KeyEvent;


//TODO: Возможно название гадость
pub trait Processable {
    type Message;

    fn update(&mut self, message: Self::Message);
    fn parse_key_event(&self, event: KeyEvent) -> Option<Self::Message>;
}