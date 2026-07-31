use crate::{
    downloader::Downloader,
    request::{authentication::AuthResponse, poll::poll_activation, resources::Resources},
};
use bytes::Bytes;
use iced::{Task, task::Handle};
use std::mem;

#[derive(Debug, Clone)]
pub enum Message {
    Authenticate,
    Initialization,
    Activate,
    Login {
        poll: String,
        qr: String,
        code: String,
    },
    SetQRCode(Bytes, String),
    SetAuthtication(AuthResponse),
    SetResources(Resources),
    SetPollHandle(Handle),
    DropPollHandle,
    GetBookList,
    ClearQRCode,
    SetUserInfo {
        email: String,
        user_key: String,
        user_id: String,
    },
    None,
}

impl Downloader {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SetAuthtication(response) => self.set_auth_token(response).into(),
            Message::SetResources(resources) => self.set_resources(resources).into(),
            Message::SetQRCode(qr_code, code) => self.set_qr(qr_code, code).into(),
            Message::Authenticate => self.authenticate().then(|r| match r {
                Ok(response) => Message::SetAuthtication(response).into(),
                Err(error) => error.display(),
            }),
            Message::Initialization => self.initialization().then(|r| match r {
                Ok(resources) => Message::SetResources(resources).into(),
                Err(error) => error.display(),
            }),
            Message::Activate => self.activate_on_web().then(|r| match r {
                Ok(message) => message.into(),
                Err(error) => error.display(),
            }),
            Message::Login {
                mut poll,
                qr,
                mut code,
            } => {
                let mut url = self.resources.sign_in_page.clone();
                self.get_qr_code(qr).then(move |r| match r {
                    Ok(qr_code) => Task::done(Message::SetQRCode(qr_code, mem::take(&mut code)))
                        .chain(
                            Task::done(poll_activation(mem::take(&mut poll), mem::take(&mut url)))
                                .then(|(task, handle)| {
                                    Task::done(Message::SetPollHandle(handle)).chain(task)
                                }),
                        ),
                    Err(error) => error.display(),
                })
            }
            Message::SetUserInfo {
                email,
                user_key,
                user_id,
            } => self.user.set_user_info(email, user_key, user_id).into(),
            Message::SetPollHandle(handle) => self.set_poll_handle(handle).into(),
            Message::DropPollHandle => self.drop_poll_handle().into(),
            Message::ClearQRCode => self.clear_qr().into(),
            Message::GetBookList => self.get_book_list().then(|r| match r {
                Ok(message) => Task::done(message),
                Err(error) => error.display(),
            }),
            Message::None => Task::none(),
        }
    }
}

impl Into<Task<Message>> for Message {
    fn into(self) -> Task<Message> {
        Task::done(self)
    }
}
