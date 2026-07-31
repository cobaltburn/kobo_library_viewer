use crate::{downloader::Token, error::Error};
use http::header;
use reqwest::{Request, Response};
use reqwest_middleware::{Middleware, Next};
use std::sync::{Arc, RwLock};

pub struct AuthRetryMiddleware {
    pub token: Arc<RwLock<Token>>,
    pub refresh_url: String,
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

        let res = next.clone().run(req, extensions).await?;

        if res.status() == reqwest::StatusCode::UNAUTHORIZED {
            if let Some(mut retry_req) = req_clone {
                let access_token = retry_req.headers().get(header::AUTHORIZATION).ok_or(
                    reqwest_middleware::Error::middleware(Error::Error(
                        "Authorization header not found".to_string(),
                    )),
                )?;

                let refresh_post = { self.token.read().unwrap().refresh_post() };

                let response = refresh_post
                    .refresh_token(access_token, &self.refresh_url)
                    .await
                    .map_err(|error| reqwest_middleware::Error::middleware(error))?;

                {
                    let mut token = self.token.write().unwrap();
                    token.access_token = response.access_token;
                    token.refresh_token = response.refresh_token;
                }

                let bearer_token = {
                    self.token
                        .read()
                        .unwrap()
                        .bearer_token()
                        .map_err(reqwest_middleware::Error::middleware)?
                };

                retry_req
                    .headers_mut()
                    .try_insert(header::AUTHORIZATION, bearer_token)
                    .map_err(reqwest_middleware::Error::middleware)?;

                return next.run(retry_req, extensions).await;
            }
        }

        Ok(res)
    }
}
