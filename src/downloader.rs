use crate::{
    action::kobo,
    message::Message,
    request::{
        AUTH, REFRESH, STORE_API, book_list::BookMetadata, kobo_client::KoboClient,
        resources::Resources,
    },
    screen::Screen,
    settings::Settings,
};
use config::Config;
use iced::{Task, futures::channel::mpsc};
use std::{
    collections::BTreeMap,
    env::home_dir,
    path::PathBuf,
    sync::{Arc, LazyLock, RwLock},
    time::Duration,
};
use tokio::time;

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
            screen: Screen::Library,
            books: Default::default(),
            current_series: Default::default(),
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
}
