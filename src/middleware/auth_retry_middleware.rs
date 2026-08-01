use crate::{
    message::Message,
    request::{authentication::AuthResponse, token::Token},
};
use http::header;
use iced::futures::channel::mpsc::UnboundedSender;
use reqwest::{Client, Request, Response};
use reqwest_middleware::{Middleware, Next};
use std::sync::{Arc, RwLock};

pub struct AuthRetryMiddleware {
    pub token: Arc<RwLock<Token>>,
    pub refresh_url: String,
    pub client: Client,
    pub on_refresh: UnboundedSender<Message>,
}

#[async_trait::async_trait]
impl Middleware for AuthRetryMiddleware {
    async fn handle(
        &self,
        req: Request,
        extensions: &mut http::Extensions,
        next: Next<'_>,
    ) -> reqwest_middleware::Result<Response> {
        let req_clone = req.try_clone();
        let response = next.clone().run(req, extensions).await?;

        if response.status() == reqwest::StatusCode::UNAUTHORIZED {
            if let Some(mut retry_req) = req_clone {
                log::info!("Auth retry called");
                let (refresh_post, access_token) = {
                    let token = self.token.read().unwrap();
                    (token.refresh_post(), token.access_token.clone())
                };

                let response: AuthResponse = self
                    .client
                    .post(&self.refresh_url)
                    .bearer_auth(access_token)
                    .json(&refresh_post)
                    .send()
                    .await?
                    .error_for_status()?
                    .json()
                    .await?;

                {
                    let mut token = self.token.write().unwrap();
                    token.access_token = response.access_token;
                    token.refresh_token = response.refresh_token;
                }

                // The write lock is released, so the save observes the new token.
                let _ = self.on_refresh.unbounded_send(Message::SaveSettings);

                let bearer_token = {
                    self.token
                        .read()
                        .unwrap()
                        .bearer_token()
                        .map_err(reqwest_middleware::Error::middleware)?
                };

                retry_req
                    .headers_mut()
                    .insert(header::AUTHORIZATION, bearer_token);

                return next.run(retry_req, extensions).await;
            }
        }

        Ok(response)
    }
}
