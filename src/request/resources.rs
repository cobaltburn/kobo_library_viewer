use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KoboConfigurationResponse {
    #[serde(rename = "Resources")]
    pub resources: Resources,
}

impl From<KoboConfigurationResponse> for Resources {
    fn from(response: KoboConfigurationResponse) -> Self {
        response.resources
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Resources {
    pub get_download_link: String,
    pub get_download_keys: String,
    pub image_url_template: String,
    pub library_sync: String,
    pub library_search: String,
    pub library_items: String,
    pub device_auth: String,
    pub device_refresh: String,
    pub sign_in_page: String,
}

impl Resources {
    pub fn image_url(&self, id: &str) -> String {
        self.image_url_template
            .replace("{ImageId}", &id)
            .replace("{Width}", "250")
            .replace("{Height}", "0")
    }
}
