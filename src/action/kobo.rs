use crate::{
    error::TaskResultExt,
    message::Message,
    request::{
        authentication::AuthResponse, kobo_client::KoboClient, poll::poll_activation,
        resources::Resources,
    },
};
use iced::{Task, task};

#[derive(Debug, Clone)]
pub enum Action {
    Authenticate,
    Initialization,
    Activate,
    Login {
        poll: String,
        qr: String,
        code: String,
    },
    SetAuthentication(AuthResponse),
    SetResources(Resources),
    SetPollHandle(task::Handle),
    DropPollHandle,
    GetBookCover(String),
    GetBookList,
    UpdateUserInfo {
        email: String,
        user_key: String,
        user_id: String,
    },
}

impl KoboClient {
    pub fn perform(&mut self, action: Action) -> Task<Message> {
        match action {
            Action::SetResources(resources) => self.set_resources(resources).into(),
            Action::SetPollHandle(handle) => self.set_poll_handle(handle).into(),
            Action::DropPollHandle => self.drop_poll_handle().into(),
            Action::SetAuthentication(response) => {
                self.set_auth_token(response);
                Task::done(Message::SaveSettings)
            }
            Action::Authenticate => self
                .authenticate()
                .ok_or_display(|response| Action::SetAuthentication(response).into()),
            Action::Initialization => self
                .initialization()
                .ok_or_display(|resources| Action::SetResources(resources).into()),
            Action::Activate => self.activate_on_web().ok_or_display(Action::into),
            Action::Login { poll, qr, code } => {
                let url = self.resources.sign_in_page.clone();
                self.get_qr_code(qr).ok_or_display(move |qr_code| {
                    let (poll_task, handle) = poll_activation(poll.clone(), url.clone());
                    Task::batch([
                        Message::SetActivation(qr_code, code.clone()).into(),
                        Action::SetPollHandle(handle).into(),
                    ])
                    .chain(poll_task)
                })
            }
            Action::UpdateUserInfo {
                email,
                user_key,
                user_id,
            } => {
                self.user.update_user_info(email, user_key, user_id);
                Task::done(Message::SaveSettings)
            }
            Action::GetBookCover(url) => self.get_book_cover(url).ok_or_display(Task::done),
            Action::GetBookList => self.get_book_list().ok_or_display(Task::done),
        }
    }
}

impl Into<Task<Message>> for Action {
    fn into(self) -> Task<Message> {
        Task::done(Message::KoboAction(self))
    }
}
