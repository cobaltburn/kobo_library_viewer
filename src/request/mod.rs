use std::cell::LazyCell;
use url::Url;

pub mod authentication;
pub mod book_list;
pub mod poll;
pub mod resources;

pub const STORE_API: LazyCell<Url> =
    LazyCell::new(|| Url::parse("https://storeapi.kobo.com/").expect("Invalid url"));
pub const INITIALIZATION: &str = "v1/initialization";
pub const AUTH_URL: LazyCell<Url> =
    LazyCell::new(|| Url::parse("https://auth.kobobooks.com/").expect("Invalid url"));
