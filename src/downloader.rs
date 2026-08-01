use crate::{
    action::kobo,
    error::{Result, TaskResultExt},
    message::Message,
    request::{
        AUTH, REFRESH, STORE_API, book_list::BookMetadata, kobo_client::KoboClient,
        resources::Resources,
    },
    settings::Settings,
};
use bytes::Bytes;
use config::Config;
use iced::{Task, futures::channel::mpsc, widget::image};
use std::{
    env::home_dir,
    path::PathBuf,
    sync::{Arc, LazyLock, RwLock},
    time::Duration,
};
use tokio::{fs, time};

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
    pub books: Vec<BookMetadata>,
    pub activation: Option<(image::Handle, String)>,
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

        // Lets the auth retry middleware ask for a save once it refreshes the token.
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
            activation: Default::default(),
            books: Default::default(),
        };

        let task = Task::done(kobo::Action::Authenticate.into())
            .chain(Task::future(async move {
                time::sleep(Duration::from_millis(500)).await;
                kobo::Action::Initialization.into()
            }))
            .chain(Task::future(async move {
                time::sleep(Duration::from_millis(1000)).await;
                kobo::Action::GetBookList.into()
            }));

        (state, Task::batch([task, Task::stream(refreshes)]))
    }

    pub fn set_qr(&mut self, qr_code: Bytes, code: String) {
        self.activation = Some((image::Handle::from_bytes(qr_code), code));
    }

    pub fn clear_activation(&mut self) {
        self.activation = None;
    }

    pub fn set_books(&mut self, books: Vec<BookMetadata>) {
        self.books = books;
    }

    pub fn set_book_cover(&mut self, id: String, image: Bytes) {
        if let Some(book) = self.books.iter_mut().find(|e| e.cover_image_id == id) {
            book.cover_image = Some(image::Handle::from_bytes(image))
        }
    }

    pub fn get_book_covers(&self) -> Task<Message> {
        let ids: Vec<_> = self
            .books
            .iter()
            .map(|e| kobo::Action::GetBookCover(e.cover_image_id.clone()).into())
            .collect();
        Task::batch(ids)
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
