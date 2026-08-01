use crate::{
    action::kobo, downloader::Downloader, error::TaskResultExt, request::book_list::BookMetadata,
};
use bytes::Bytes;
use iced::Task;

#[derive(Debug, Clone)]
pub enum Message {
    KoboAction(kobo::Action),
    SetActivation(Bytes, String),
    SetBooks(Vec<BookMetadata>),
    SetBookCover(String, Bytes),
    ClearActivation,
    SaveSettings,
    GetBookCovers,
}

impl Downloader {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::KoboAction(action) => self.client.perform(action),
            Message::SetActivation(qr_code, code) => self.set_qr(qr_code, code).into(),
            Message::SetBooks(books) => {
                self.set_books(books);
                Task::done(Message::GetBookCovers)
            }
            Message::ClearActivation => self.clear_activation().into(),
            Message::SaveSettings => self.save_settings().ok_or_display(|_| Task::none()),
            Message::SetBookCover(id, image) => self.set_book_cover(id, image).into(),
            Message::GetBookCovers => self.get_book_covers(),
        }
    }
}

impl Into<Task<Message>> for Message {
    fn into(self) -> Task<Message> {
        Task::done(self)
    }
}

impl From<kobo::Action> for Message {
    fn from(action: kobo::Action) -> Self {
        Message::KoboAction(action)
    }
}
