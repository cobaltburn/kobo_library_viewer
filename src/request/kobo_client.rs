use crate::{
    action::kobo,
    error::{Error, Result},
    message::Message,
    middleware::{auth_init::AuthInit, auth_retry_middleware::AuthRetryMiddleware},
    parse::html::{parse_code, parse_poll_path, parse_qr_path},
    request::{
        INITIALIZATION, STORE_API,
        authentication::AuthResponse,
        book_list::{BookMetadata, LibrarySyncEntry},
        resources::{KoboConfigurationResponse, Resources},
        token::Token,
    },
    user::{
        AFFILIATE, APPLICATION_VERSION, DEFAULT_PLATFORM_ID, DEVICE_OS, DEVICE_OS_VERSION, User,
    },
};
use bytes::Bytes;
use iced::{Task, futures::channel::mpsc, task};
use reqwest::Client;
use reqwest_middleware::{ClientBuilder, ClientWithMiddleware};
use std::{
    collections::HashMap,
    mem,
    sync::{Arc, RwLock},
};
use url::Url;

#[derive(Debug, Clone)]
pub struct KoboClient {
    pub user: User,
    pub client: Client,
    pub resources: Resources,
    pub auth_token: Option<Arc<RwLock<Token>>>,
    pub poll_handle: Option<task::Handle>,
    pub on_refresh: mpsc::UnboundedSender<Message>,
}

const TOKEN_TYPE: &str = "Bearer";
const SYNC_TOKEN_HEADER: &str = "x-kobo-synctoken";
const SYNC_HEADER: &str = "x-kobo-sync";

impl KoboClient {
    pub fn authenticate(&self) -> Task<Result<AuthResponse>> {
        let (client, request) = self
            .client
            .post(&self.resources.device_auth)
            .json(&self.user.auth_post())
            .build_split();
        Task::future(async move {
            let response = client.execute(request?).await?.error_for_status()?;
            let content = response.json::<AuthResponse>().await?;
            if content.token_type != TOKEN_TYPE {
                return Err(Error::Error(String::from("Invalid token type")));
            }
            Ok(content)
        })
    }

    pub fn initialization(&self) -> Task<Result<Resources>> {
        let url = STORE_API.join(INITIALIZATION).unwrap();
        let client = self.client_with_auth();
        let request = self.client.get(url).build();
        Task::future(async move {
            let response = client?.execute(request?).await?.error_for_status()?;
            let resources = response.json::<KoboConfigurationResponse>().await?;
            Ok(resources.resources)
        })
    }

    pub fn activate_on_web(&self) -> Task<Result<kobo::Action>> {
        let (client, request) = self
            .client
            .get(&self.resources.sign_in_page)
            .query(&[
                ("pwspid", DEFAULT_PLATFORM_ID),
                ("wsa", AFFILIATE),
                ("pwsdid", self.user.device_id.as_str()),
                ("pwsav", APPLICATION_VERSION),
                ("pwsdm", DEFAULT_PLATFORM_ID),
                ("pwspos", DEVICE_OS),
                ("pwspov", DEVICE_OS_VERSION),
            ])
            .build_split();
        Task::future(async move {
            let response = client.execute(request?).await?.error_for_status()?;
            let html = response.text().await?;

            let poll = parse_poll_path(&html)?;
            let qr = parse_qr_path(&html)?;
            let code = parse_code(&html)?;

            Ok(kobo::Action::Login { code, qr, poll })
        })
    }

    pub fn get_qr_code(&self, qr_path: String) -> Task<Result<Bytes>> {
        let client = self.client.clone();
        let auth_url = Url::parse(&self.resources.sign_in_page);
        Task::future(async move {
            let url = auth_url?.join(&qr_path)?;
            let response = client.get(url).send().await?.error_for_status()?;
            let image = response.bytes().await?;
            Ok(image)
        })
    }

    pub fn get_book_list(&self) -> Task<Result<Message>> {
        let client = self.client_with_auth();
        let url = self.resources.library_sync.clone();
        Task::future(async move {
            let mut books: Vec<BookMetadata> = Vec::new();
            let mut sync_token = None;
            let client = client?;
            loop {
                let mut builder = client.get(url.clone());
                if let Some(sync_token) = sync_token {
                    builder = builder.header(SYNC_TOKEN_HEADER, sync_token);
                }

                let mut response = client.execute(builder.build()?).await?.error_for_status()?;

                let headers = mem::take(response.headers_mut());
                let content = response.json::<Vec<LibrarySyncEntry>>().await?;
                let mut content = content
                    .into_iter()
                    .filter(|e| e.new_entitlement.book_entitlement.accessibility != "Preview")
                    .map(From::from)
                    .collect();
                books.append(&mut content);

                let sync_result = headers.get(SYNC_HEADER).and_then(|h| h.to_str().ok());

                if sync_result.is_some_and(|e| e == "continue") {
                    sync_token = headers.get(SYNC_TOKEN_HEADER).cloned();
                } else {
                    break;
                }
            }
            let mut series: HashMap<_, Vec<_>> =
                books.into_iter().fold(HashMap::new(), |mut acc, b| {
                    acc.entry(b.series.id.clone()).or_default().push(b);
                    acc
                });
            series
                .iter_mut()
                .for_each(|(_, e)| e.sort_unstable_by_key(|e| e.series.number_float));
            let mut series: Vec<_> = series.into_iter().collect();
            series.sort_unstable_by_key(|(_, e)| e.first().map(|e| e.series.name.clone()));
            let books: Vec<_> = series.into_iter().flat_map(|(_, e)| e).collect();

            Ok(Message::SetBooks(books))
        })
    }

    pub fn get_book_cover(&self, id: String) -> Task<Result<Message>> {
        let url = self.resources.image_url(&id);
        let (client, request) = self.client.get(url).build_split();
        Task::future(async move {
            let response = client.execute(request?).await?.error_for_status()?;
            let bytes = response.bytes().await?;
            Ok(Message::SetBookCover(id, bytes))
        })
    }

    pub fn client_with_auth(&self) -> Result<ClientWithMiddleware> {
        let auth_token = self
            .auth_token
            .as_ref()
            .ok_or(Error::Error("Auth token has not been set".to_string()))?;

        let client = ClientBuilder::new(self.client.clone())
            .with(AuthRetryMiddleware {
                token: auth_token.clone(),
                refresh_url: self.resources.device_refresh.clone(),
                client: self.client.clone(),
                on_refresh: self.on_refresh.clone(),
            })
            .with_init(AuthInit(auth_token.clone()))
            .build();
        Ok(client)
    }
}

impl KoboClient {
    pub fn set_auth_token(&mut self, response: AuthResponse) {
        self.auth_token = Some(Arc::new(RwLock::new(Token {
            access_token: response.access_token,
            refresh_token: response.refresh_token,
        })));

        if response.user_key.is_some() {
            self.user.user_key = response.user_key;
        }
    }

    pub fn set_resources(&mut self, resources: Resources) {
        self.resources = resources
    }

    pub fn set_poll_handle(&mut self, handle: task::Handle) {
        self.poll_handle = Some(handle.abort_on_drop());
    }

    pub fn drop_poll_handle(&mut self) {
        self.poll_handle = None;
    }
}
