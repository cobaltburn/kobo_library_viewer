use iced::advanced::image;
use serde::{Deserialize, Serialize};

use crate::action::kobo;

/// A single element of the top-level JSON array.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct LibrarySyncEntry {
    pub new_entitlement: NewEntitlement,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct NewEntitlement {
    pub book_entitlement: BookEntitlement,
    // pub reading_state: ReadingState,
    pub book_metadata: BookMetadata,
}

// ---------------------------------------------------------------------
// BookEntitlement
// ---------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BookEntitlement {
    pub accessibility: String,
}

// ---------------------------------------------------------------------
// BookMetadata
// ---------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BookMetadata {
    pub cross_revision_id: String,
    pub revision_id: String,
    #[serde(default)]
    pub active_revision_id: Option<String>,
    pub publisher: Publisher,
    pub publication_date: String,
    pub language: String,
    pub isbn: String,
    /// UUID referencing the primary genre; see also `categories`.
    pub genre: String,
    pub cover_image_id: String,
    pub cover_image_url: String,
    pub work_id: String,
    pub external_ids: Vec<serde_json::Value>,
    pub contributor_roles: Vec<ContributorRole>,
    pub contributors: Vec<String>,
    pub entitlement_id: String,
    pub title: String,
    // /// HTML description.
    // pub description: String,
    pub categories: Vec<String>,
    pub related_group_id: String,
    pub series: Series,
    pub locale: Locale,
    pub phonetic_pronunciations: PhoneticPronunciations,
    pub download_urls: Vec<DownloadUrl>,

    #[serde(skip)]
    pub cover_image: Option<image::Handle>,
}

impl BookMetadata {
    pub fn action_download_book(&self) -> kobo::Action {
        kobo::Action::DownloadBook {
            title: self.title.clone(),
            product_id: self.revision_id.clone(),
        }
    }
}

impl From<LibrarySyncEntry> for BookMetadata {
    fn from(value: LibrarySyncEntry) -> Self {
        value.new_entitlement.book_metadata
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Publisher {
    pub name: String,
    pub imprint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ContributorRole {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Series {
    pub id: String,
    pub name: String,
    pub number: String,
    pub number_float: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Locale {
    pub country_code: String,
    pub language_code: String,
    pub script_code: String,
}

/// Note: unlike the rest of `BookMetadata`, these keys are camelCase in the
/// source JSON, not PascalCase.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhoneticPronunciations {
    pub attribution_kana: String,
    pub publisher_kana: String,
    pub series_kana: String,
    pub title_kana: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DownloadUrl {
    pub drm_type: String,
    pub format: String,
    pub url: String,
    pub platform: String,
    pub size: i64,
}
