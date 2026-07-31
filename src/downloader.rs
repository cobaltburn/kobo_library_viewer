use crate::{
    error::{Error, Result},
    message::Message,
    middleware::{auth_init::AuthInit, auth_retry_middleware::AuthRetryMiddleware},
    parse::html::{parse_code, parse_poll_path, parse_qr_path},
    request::{
        INITIALIZATION, STORE_API,
        authentication::{AuthRefresh, AuthResponse},
        book_list::{LibrarySyncEntry, NewEntitlement},
        resources::{KoboConfigurationResponse, Resources},
    },
    user::{
        AFFILIATE, APPLICATION_VERSION, DEFAULT_PLATFORM_ID, DEVICE_OS, DEVICE_OS_VERSION, User,
    },
};
use base64::{Engine as _, engine::general_purpose};
use bytes::Bytes;
use http::HeaderValue;
use iced::{Task, application::BootFn, task, widget::image};
use reqwest::Client;
use reqwest_middleware::ClientBuilder;
use std::sync::{Arc, RwLock};
use url::Url;

const TOKEN_TYPE: &str = "Bearer";

#[derive(Debug)]
pub struct Downloader {
    pub user: User,
    pub client: Client,
    pub resources: Resources,
    pub auth_token: Option<Arc<RwLock<Token>>>,
    pub qr_code: Option<image::Handle>,
    pub activation_code: Option<String>,
    pub poll_handle: Option<task::Handle>,
}

impl Default for Downloader {
    fn default() -> Self {
        let client = reqwest::Client::builder()
            .cookie_store(true)
            .build()
            .expect("Invalid client");

        Self {
            client,
            user: User::default(),
            resources: Default::default(),
            auth_token: None,
            qr_code: Default::default(),
            activation_code: Default::default(),
            poll_handle: Default::default(),
        }
    }
}

impl BootFn<Downloader, Message> for Downloader {
    fn boot(&self) -> (Downloader, Task<Message>) {
        let mut state = Downloader::default();
        state.resources.device_auth = STORE_API.join("v1/auth/device").unwrap().to_string();
        let task = state
            .authenticate()
            .then(|r| match r {
                Ok(response) => Message::SetAuthtication(response).into(),
                Err(error) => error.display(),
            })
            .chain(Task::done(Message::Initialization));

        (state, task)
    }
}

impl Downloader {
    pub fn set_auth_token(&mut self, response: AuthResponse) {
        self.auth_token = Some(Arc::new(RwLock::new(Token {
            access_token: response.access_token,
            refresh_token: response.refresh_token,
        })));

        if let Some(user_key) = self.user.user_key.as_mut() {
            *user_key = response.user_key;
        }
    }

    pub fn set_resources(&mut self, resources: Resources) {
        self.resources = resources
    }

    pub fn set_qr(&mut self, qr_code: Bytes, code: String) {
        self.qr_code = Some(image::Handle::from_bytes(qr_code));
        self.activation_code = Some(code);
    }

    pub fn clear_qr(&mut self) {
        self.qr_code = None;
        self.activation_code = None;
    }

    pub fn set_poll_handle(&mut self, handle: task::Handle) {
        self.poll_handle = Some(handle.abort_on_drop());
    }

    pub fn drop_poll_handle(&mut self) {
        self.poll_handle = None;
    }

    pub fn authenticate(&self) -> Task<Result<AuthResponse>> {
        let auth_post = self.user.auth_post();
        let request = self
            .client
            .post(&self.resources.device_auth)
            .json(&auth_post)
            .build();
        let client = self.client.clone();
        Task::future(async move {
            let response = client.execute(request?).await?.error_for_status()?;
            let content = response.json::<AuthResponse>().await?;
            log::debug!("content: {:#?}", content);
            if content.token_type != TOKEN_TYPE {
                return Err(Error::Error(String::from("Invalid token type")));
            }
            Ok(content)
        })
    }

    pub fn initialization(&self) -> Task<Result<Resources>> {
        let auth_token = match &self.auth_token {
            Some(token) => token,
            None => {
                return Task::done(Err(Error::Error("Auth token has not been set".to_string())));
            }
        };

        let client = ClientBuilder::new(self.client.clone())
            .with_init(AuthInit(auth_token.clone()))
            .build();
        Task::future(async move {
            let response = client
                .get(STORE_API.join(INITIALIZATION).unwrap())
                .send()
                .await?
                .error_for_status()?;

            let resources = response
                .json::<KoboConfigurationResponse>()
                .await?
                .resources;
            Ok(resources)
        })
    }

    pub fn activate_on_web(&self) -> Task<Result<Message>> {
        let request = self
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
            .build();
        let client = self.client.clone();
        Task::future(async move {
            let response = client.execute(request?).await?.error_for_status()?;
            let html = response.text().await?;

            let poll = parse_poll_path(&html)?;
            let qr = parse_qr_path(&html)?;
            let code = parse_code(&html)?;

            Ok(Message::Login { code, qr, poll })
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
        let auth_token = match &self.auth_token {
            Some(token) => token,
            None => {
                return Task::done(Err(Error::Error("Auth token has not been set".to_string())));
            }
        };

        let client = ClientBuilder::new(self.client.clone())
            .with(AuthRetryMiddleware {
                token: auth_token.clone(),
                refresh_url: self.resources.device_refresh.clone(),
            })
            .with_init(AuthInit(auth_token.clone()))
            .build();
        let request = client.get(&self.resources.library_sync).build();
        Task::future(async move {
            let response = client.execute(request?).await?.error_for_status()?;
            let content = response.json::<Vec<LibrarySyncEntry>>().await?;
            let content: Vec<NewEntitlement> = content.into_iter().map(From::from).collect();
            log::info!("content: {:#?}", content);
            Ok(Message::None)
        })
    }
}

#[derive(Debug, Clone)]
pub struct Token {
    pub access_token: String,
    pub refresh_token: String,
}

impl Token {
    pub fn refresh_post(&self) -> AuthRefresh {
        let client_key = general_purpose::STANDARD.encode(DEFAULT_PLATFORM_ID);
        AuthRefresh {
            app_version: String::from(APPLICATION_VERSION),
            client_key,
            platform_id: String::from(DEFAULT_PLATFORM_ID),
            refresh_token: self.refresh_token.clone(),
        }
    }

    pub fn bearer_token(&self) -> Result<HeaderValue> {
        let token = HeaderValue::from_str(&format!("Bearer {}", self.access_token))?;
        Ok(token)
    }
}
