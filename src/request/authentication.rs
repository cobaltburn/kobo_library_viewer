use crate::error::Result;
use http::{HeaderValue, header};
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct AuthRefresh {
    pub app_version: String,
    pub client_key: String,
    pub platform_id: String,
    pub refresh_token: String,
}

impl AuthRefresh {
    pub async fn refresh_token(
        &self,
        access_token: &HeaderValue,
        url: &str,
    ) -> Result<AuthResponse> {
        let response = Client::new()
            .post(url)
            .header(header::AUTHORIZATION, access_token)
            .json(self)
            .send()
            .await?;
        Ok(response.json().await?)
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct AuthPost<'a> {
    pub affiliate_name: &'a str,
    pub app_version: &'a str,
    pub client_key: String,
    pub device_id: &'a str,
    pub platform_id: &'a str,
    pub serial_number: &'a str,
    pub user_key: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct AuthResponse {
    pub access_token: String,
    pub token_type: String,
    pub refresh_token: String,
    pub user_key: String,
}
