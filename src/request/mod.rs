use std::sync::LazyLock;
use url::Url;

pub mod authentication;
pub mod book_list;
pub mod content_info;
pub mod kobo_client;
pub mod poll;
pub mod resources;
pub mod token;

pub static STORE_API: LazyLock<Url> =
    LazyLock::new(|| Url::parse("https://storeapi.kobo.com/").expect("Invalid url"));
pub const INITIALIZATION: &str = "v1/initialization";
pub const AUTH: &str = "v1/auth/device";
pub const REFRESH: &str = "v1/auth/refresh";
