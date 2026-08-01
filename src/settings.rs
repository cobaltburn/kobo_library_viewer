use crate::{request::token::Token, user::User};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Settings {
    pub user: Option<User>,
    pub auth_token: Option<Token>,
}
