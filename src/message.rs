use crate::{
    action::kobo,
    downloader::{CONFIG_FILE, Downloader},
    error::Result,
    error::TaskResultExt,
    request::book_list::BookMetadata,
    screen::Screen,
    settings::Settings,
};
use bytes::Bytes;
use iced::{Task, widget::image};
use std::collections::BTreeMap;
use tokio::fs;

#[derive(Debug, Clone)]
pub enum Message {
    KoboAction(kobo::Action),
    SetActivation(Bytes, String),
    SetBooks(BTreeMap<String, Vec<BookMetadata>>),
    SetBookCover(String, Bytes),
    ClearActivation,
    SaveSettings,
    GetBookCovers,
    SeriesSelect(String),
}

impl Downloader {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::KoboAction(action) => self.client.perform(action),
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

impl Downloader {
    pub fn set_login(&mut self, qr_code: Bytes, code: String) {
        self.screen = Screen::Login(image::Handle::from_bytes(qr_code), code);
    }

    pub fn set_library(&mut self) {
        self.screen = Screen::Library;
    }

    pub fn set_books(&mut self, books: BTreeMap<String, Vec<BookMetadata>>) {
        self.books = books;
    }

    pub fn books(&self) -> impl Iterator<Item = &BookMetadata> {
        self.books.values().flatten()
    }

    pub fn books_mut(&mut self) -> impl Iterator<Item = &mut BookMetadata> {
        self.books.values_mut().flatten()
    }

    pub fn set_book_cover(&mut self, id: String, image: Bytes) {
        if let Some(book) = self.books_mut().find(|e| e.cover_image_id == id) {
            book.cover_image = Some(image::Handle::from_bytes(image))
        }
    }

    pub fn get_book_covers(&self) -> Task<Message> {
        let ids: Vec<_> = self
            .books()
            .map(|e| kobo::Action::GetBookCover(e.cover_image_id.clone()).into())
            .collect();

        Task::batch(ids)
    }

    pub fn set_current_series(&mut self, series: String) {
        self.current_series = Some(series)
    }

    pub fn save_settings(&self) -> Task<Result<()>> {
        let auth_token = self
            .client
            .auth_token
            .as_ref()
            .map(|token| token.read().unwrap().clone());

        let settings = Settings {
            user: Some(self.client.user.clone()),
            auth_token,
        };

        Task::future(async move {
            let contents = serde_json::to_string_pretty(&settings)?;
            fs::write(&*CONFIG_FILE, contents.as_str()).await?;
            Ok(())
        })
    }
}
