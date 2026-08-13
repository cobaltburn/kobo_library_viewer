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
    SerdeJsonError(#[from] serde_json::Error),

    #[error(transparent)]
    InvalidHeaderValueError(#[from] http::header::InvalidHeaderValue),

    #[error(transparent)]
    InvalidLengthError(#[from] aes::cipher::InvalidLength),

    #[error(transparent)]
    BlockPaddingError(#[from] aes::cipher::block_padding::Error),

    #[error(transparent)]
    Base64DecodeError(#[from] base64::DecodeError),

    #[error(transparent)]
    ZipError(#[from] zip::result::ZipError),

    #[error(transparent)]
    QuickXmlError(#[from] quick_xml::errors::Error),

    #[error(transparent)]
    QuickXmlAttrError(#[from] quick_xml::events::attributes::AttrError),

    #[error(transparent)]
    Utf8Error(#[from] std::str::Utf8Error),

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

pub trait TaskResultExt<T> {
    /// Continues with `f` on success, or shows the error in a dialog.
    fn ok_or_display<M: Clone + MaybeSend + 'static>(
        self,
        f: impl Fn(T) -> Task<M> + MaybeSend + 'static,
    ) -> Task<M>;
}

impl<T: MaybeSend + 'static> TaskResultExt<T> for Task<Result<T>> {
    fn ok_or_display<M: Clone + MaybeSend + 'static>(
        self,
        f: impl Fn(T) -> Task<M> + MaybeSend + 'static,
    ) -> Task<M> {
        self.then(move |result| match result {
            Ok(value) => f(value),
            Err(error) => error.display(),
        })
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
