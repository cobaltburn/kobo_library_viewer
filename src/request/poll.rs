use crate::{
    action::kobo,
    error::{Error, Result},
    message::Message,
};
use iced::{Task, task::Handle};
use serde::Deserialize;
use std::time::Duration;
use std::{collections::HashMap, ops::Deref};
use tokio::time::{Instant, interval};
use tokio_stream::{StreamExt as _, wrappers::IntervalStream};
use url::Url;

pub fn poll_activation(poll_path: String, url: String) -> (Task<Message>, Handle) {
    let deadline = Instant::now() + Duration::from_mins(5);
    let interval = interval(Duration::from_millis(500));
    let stream = IntervalStream::new(interval)
        .take_while(move |_| Instant::now() < deadline)
        .map(move |_| poll_path.clone())
        .throttle(Duration::from_millis(500));

    Task::stream(stream)
        .then(move |path| {
            let url = url.clone();
            Task::future(async move {
                let client = reqwest::Client::builder().build().expect("Invalid client");
                let url = Url::parse(&url)?.join(&path)?;
                let response = client.post(url).send().await?.error_for_status()?;
                let response = response.json::<PollResponse>().await?;
                Ok(response)
            })
        })
        .and_then(|r| match (r.status.as_str(), r.redirect_url) {
            ("Complete", Some(url)) => Task::done(parse_user_info(url)),
            ("Complete", None) => Task::done(Err(Error::Error(format!("Missing redirect url")))),
            ("Pending", _) => Task::none(),
            _ => Task::done(Err(Error::Error(format!("Invalid Status: {}", r.status)))),
        })
        .then(|r| {
            Task::done(kobo::Action::DropPollHandle.into())
                .chain(match r {
                    Ok(message) => Task::done(message).chain(kobo::Action::Authenticate.into()),
                    Err(error) => error.display(),
                })
                .chain(Message::ClearActivation.into())
        })
        .abortable()
}

pub fn parse_user_info(url: String) -> Result<Message> {
    let url = Url::parse(&url)?;
    let pairs: HashMap<_, _> = url.query_pairs().collect();
    let email = pairs.get("email").ok_or("Url missing email")?.deref();
    let user_id = pairs.get("userId").ok_or("Url missing user id")?.deref();
    let user_key = pairs.get("userKey").ok_or("Url missing user key")?.deref();
    Ok(kobo::Action::UpdateUserInfo {
        email: email.to_owned(),
        user_key: user_key.to_owned(),
        user_id: user_id.to_owned(),
    }
    .into())
}

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct PollResponse {
    pub status: String,
    pub redirect_url: Option<String>,
}
