use std::sync::LazyLock;
use url::Url;

mod authentication;
mod book_list;
mod content_info;
mod kobo_client;
mod poll;
mod resources;
mod token;

pub use authentication::*;
pub use book_list::*;
pub use content_info::*;
pub use kobo_client::*;
pub use poll::*;
pub use resources::*;
pub use token::*;

pub static STORE_API: LazyLock<Url> =
    LazyLock::new(|| Url::parse("https://storeapi.kobo.com/").expect("Invalid url"));
pub const INITIALIZATION: &str = "v1/initialization";
pub const AUTH: &str = "v1/auth/device";
pub const REFRESH: &str = "v1/auth/refresh";
