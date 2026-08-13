use crate::{
    action::kobo,
    error::Result,
    message::Message,
    request::{
        AUTH, REFRESH, STORE_API, book_list::BookMetadata, kobo_client::KoboClient,
        resources::Resources,
    },
    screen::Screen,
    settings::Settings,
};
use bytes::Bytes;
use config::Config;
use iced::{Task, futures::channel::mpsc, widget::image};
use std::{
    collections::BTreeMap,
    env::home_dir,
    path::PathBuf,
    sync::{Arc, LazyLock, RwLock},
};
use tokio::fs;

pub static CONFIG_FILE: LazyLock<PathBuf> = LazyLock::new(|| {
    home_dir()
        .expect("How you have no home directory")
        .join(".config")
        .join("kobo-library-viewer")
        .join("config.json")
});

#[derive(Debug, Clone)]
pub struct Downloader {
    pub client: KoboClient,
    pub books: BTreeMap<String, Vec<BookMetadata>>,
    pub current_series: Option<String>,
    pub screen: Screen,
}

impl Downloader {
    pub fn new() -> (Self, Task<Message>) {
        let settings = Config::builder()
            .add_source(config::File::from(CONFIG_FILE.clone()).required(false))
            .build()
            .unwrap()
            .try_deserialize::<Settings>()
            .unwrap_or_default();

        let client = reqwest::Client::builder()
            .cookie_store(true)
            .build()
            .expect("Invalid client");

        let (on_refresh, refreshes) = mpsc::unbounded();

        let state = Self {
            client: KoboClient {
                user: settings.user.unwrap_or_default(),
                client,
                resources: Resources {
                    device_auth: STORE_API.join(AUTH).unwrap().to_string(),
                    device_refresh: STORE_API.join(REFRESH).unwrap().to_string(),
                    ..Default::default()
                },
                auth_token: settings
                    .auth_token
                    .map(|token| Arc::new(RwLock::new(token))),
                poll_handle: Default::default(),
                on_refresh,
            },
            screen: Screen::Library,
            books: Default::default(),
            current_series: Default::default(),
        };

        let task = Message::chain([
            kobo::Action::Authenticate.into(),
            kobo::Action::Initialization.into(),
            kobo::Action::GetBookList.into(),
        ]);

        (state, Task::batch([task, Task::stream(refreshes)]))
    }

    pub fn set_login(&mut self, qr_code: Bytes, code: String) {
        self.screen = Screen::Login(image::Handle::from_bytes(qr_code), code);
    }

    pub fn set_library(&mut self) {
        self.screen = Screen::Library;
    }

    pub fn set_books(&mut self, books: BTreeMap<String, Vec<BookMetadata>>) {
        self.books = books;
    }

    /// Books of the selected series, or every book when no series is selected.
    pub fn visible_books(&self) -> impl Iterator<Item = &BookMetadata> {
        let selected = self.current_series.as_deref();
        self.books
            .iter()
            .filter(move |(series, _)| selected.is_none_or(|s| s == series.as_str()))
            .flat_map(|(_, books)| books)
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
            .map(|e| kobo::Action::GetBookCover(e.cover_image_id.clone()))
            .map(Into::into)
            .collect();

        Task::batch(ids)
    }

    pub fn set_current_series(&mut self, series: Option<String>) {
        self.current_series = series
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
