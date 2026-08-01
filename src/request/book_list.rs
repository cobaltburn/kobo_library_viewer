use iced::advanced::image;
use serde::{Deserialize, Serialize};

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
    pub reading_state: ReadingState,
    pub book_metadata: BookMetadata,
}

impl From<LibrarySyncEntry> for NewEntitlement {
    fn from(value: LibrarySyncEntry) -> Self {
        value.new_entitlement
    }
}

// ---------------------------------------------------------------------
// BookEntitlement
// ---------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BookEntitlement {
    pub accessibility: String,
    pub active_period: ActivePeriod,
    pub is_removed: bool,
    pub status: String,
    pub cross_revision_id: String,
    pub revision_id: String,
    pub is_hidden_from_archive: bool,
    pub id: String,
    pub created: String,
    pub last_modified: String,
    pub is_locked: bool,
    pub origin_category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ActivePeriod {
    pub from: String,
}

// ---------------------------------------------------------------------
// ReadingState
// ---------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ReadingState {
    pub entitlement_id: String,
    pub created: String,
    pub last_modified: String,
    pub status_info: StatusInfo,
    pub statistics: Statistics,
    pub current_bookmark: CurrentBookmark,
    pub priority_timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct StatusInfo {
    pub last_modified: String,
    pub status: String,
    pub times_started_reading: i64,
    #[serde(default)]
    pub last_time_finished: Option<String>,
    #[serde(default)]
    pub last_time_started_reading: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Statistics {
    pub last_modified: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CurrentBookmark {
    pub last_modified: String,
    #[serde(default)]
    pub content_source_progress_percent: Option<i64>,
    #[serde(default)]
    pub progress_percent: Option<i64>,
    #[serde(default)]
    pub location: Option<BookmarkLocation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BookmarkLocation {
    pub source: String,
    #[serde(rename = "Type")]
    pub location_type: String,
    pub value: String,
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
    pub slug: String,
    pub cover_image_id: String,
    pub cover_image_url: String,
    pub is_social_enabled: bool,
    pub work_id: String,
    pub external_ids: Vec<serde_json::Value>,
    pub is_pre_order: bool,
    pub contributor_roles: Vec<ContributorRole>,
    pub contributors: Vec<String>,
    pub is_internet_archive: bool,
    pub is_annotation_export_enabled: bool,
    #[serde(rename = "IsAISummaryEnabled")]
    pub is_ai_summary_enabled: bool,
    pub accessibility_details: AccessibilityDetails,
    pub entitlement_id: String,
    pub title: String,
    /// HTML description.
    pub description: String,
    pub categories: Vec<String>,
    pub related_group_id: String,
    pub series: Series,
    pub locale: Locale,
    pub phonetic_pronunciations: PhoneticPronunciations,
    pub current_display_price: DisplayPrice,
    pub current_love_display_price: LoveDisplayPrice,
    pub is_eligible_for_kobo_love: bool,
    pub download_urls: Vec<DownloadUrl>,

    #[serde(skip)]
    pub cover_image: Option<image::Handle>,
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
pub struct AccessibilityDetails {
    pub is_fixed_layout: bool,
    pub is_text_to_speech_allowed: bool,
    pub primary_content_type: String,
    pub content_types: Vec<String>,
    #[serde(rename = "EPubAccessibilities")]
    pub e_pub_accessibilities: Vec<String>,
    pub hazard_warning_types: Vec<String>,
    pub is_accessible: bool,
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
pub struct DisplayPrice {
    pub currency_code: String,
    /// Smallest currency unit (e.g. yen, or cents), not a decimal amount.
    pub total_amount: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct LoveDisplayPrice {
    pub total_amount: i64,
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
