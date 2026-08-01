use crate::request::token::Token;
use reqwest_middleware::{RequestBuilder, RequestInitialiser};
use std::sync::{Arc, RwLock};

pub struct AuthInit(pub Arc<RwLock<Token>>);

impl RequestInitialiser for AuthInit {
    fn init(&self, req: RequestBuilder) -> RequestBuilder {
        req.bearer_auth(&self.0.read().unwrap().access_token)
    }
}
