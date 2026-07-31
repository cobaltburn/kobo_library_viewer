use iced::{Task, advanced::graphics::futures::MaybeSend};
use thiserror::Error;
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    ReqwestError(#[from] reqwest::Error),

    #[error(transparent)]
    ReqwestMiddlewareError(#[from] reqwest_middleware::Error),

    #[error(transparent)]
    HtmlParseError(#[from] tl::ParseError),

    #[error(transparent)]
    UrlParseError(#[from] url::ParseError),

    #[error(transparent)]
    StdIoError(#[from] std::io::Error),

    #[error(transparent)]
    InvalidHeaderValueError(#[from] http::header::InvalidHeaderValue),

    #[error("Error: {0:?}")]
    Error(String),
}

impl From<&str> for Error {
    fn from(error: &str) -> Self {
        Error::Error(error.to_string())
    }
}

impl From<String> for Error {
    fn from(error: String) -> Self {
        Error::Error(error)
    }
}

impl Error {
    pub fn display<T: Clone + MaybeSend + 'static>(self) -> Task<T> {
        Task::future(display_error(self)).discard()
    }
}

pub async fn display_error<T: Into<Error>>(error: T) {
    let error: Error = error.into();
    log::error!("{:#?}", error);
    _ = rfd::AsyncMessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_description(error.to_string())
        .set_buttons(rfd::MessageButtons::Ok)
        .set_title("error message")
        .show()
        .await;
}
