use crate::{
    action::kobo, downloader::Downloader, error::TaskResultExt, request::book_list::BookMetadata,
};
use bytes::Bytes;
use iced::Task;
use std::collections::{BTreeMap, VecDeque};

#[derive(Debug, Clone)]
pub enum Message {
    KoboAction(kobo::Action),
    Chain(VecDeque<Message>),
    SetActivation(Bytes, String),
    SetBooks(BTreeMap<String, Vec<BookMetadata>>),
    SetBookCover(String, Bytes),
    ClearActivation,
    SaveSettings,
    GetBookCovers,
    SeriesSelect(Option<String>),
}

impl Message {
    /// Runs each message in order, only starting one once the task spawned by
    /// the previous one has run to completion.
    pub fn chain(messages: impl IntoIterator<Item = Message>) -> Task<Message> {
        Task::done(Message::Chain(messages.into_iter().collect()))
    }
}

impl Downloader {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::KoboAction(action) => self.client.perform(action),
            Message::Chain(mut remaining) => {
                let Some(message) = remaining.pop_front() else {
                    return Task::none();
                };

                let task = self.update(message);
                match remaining.is_empty() {
                    true => task,
                    false => task.chain(Task::done(Message::Chain(remaining))),
                }
            }
            Message::ClearActivation => self.set_library().into(),
            Message::SeriesSelect(series) => self.set_current_series(series).into(),
            Message::SetBookCover(id, image) => self.set_book_cover(id, image).into(),
            Message::SetActivation(qr_code, code) => self.set_login(qr_code, code).into(),
            Message::SetBooks(books) => {
                self.set_books(books);
                Task::done(Message::GetBookCovers)
            }
            Message::SaveSettings => self.save_settings().ok_or_display(|_| Task::none()),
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
