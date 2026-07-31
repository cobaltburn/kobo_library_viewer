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

mod kobo_bool {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(value: &bool, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(if *value { "True" } else { "False" })
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<bool, D::Error>
    where
        D: Deserializer<'de>,
    {
        match String::deserialize(deserializer)?.as_str() {
            "True" => Ok(true),
            "False" => Ok(false),
            other => Err(serde::de::Error::custom(format!(
                "expected Kobo boolean flag \"True\" or \"False\", got {other:?}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Resources {
    // ------------------------------------------------------------------
    // storeapi.kobo.com v2 endpoints
    // ------------------------------------------------------------------
    pub user_tasteprofile_genre: String,
    pub user_tasteprofile_complete: String,
    pub sepa_banks: String,
    pub morebyauthor: String,
    pub related: String,
    pub featuredlist2: String,
    pub topproducts: String,
    pub geography_data: String,
    pub bam: String,
    pub tracking: String,
    pub personalizedrecommendations: String,
    pub ereaderdevices: String,
    pub contributorsv2: String,
    pub productsv2: String,
    pub productstatebyslug: String,
    pub productstatebyid: String,
    pub productbyslug: String,
    pub productbyid: String,
    pub categoriesv2: String,

    // ------------------------------------------------------------------
    // storeapi.kobo.com v1 endpoints
    // ------------------------------------------------------------------
    pub user_wishlist: String,
    pub user_platform: String,
    pub user_profile: String,
    pub user_linked_accounts: String,
    pub get_download_link: String,
    pub get_download_keys: String,
    pub checkout_borrowed_book: String,
    pub library_sync: String,
    pub library_search: String,
    pub library_items: String,
    pub add_entitlement: String,
    pub delete_entitlement: String,
    pub tags: String,
    pub autocomplete: String,
    pub user_reviews: String,
    pub user_ratings: String,
    pub user_recommendations: String,
    pub shelfie_recommendations: String,
    pub recommendations: String,
    pub featured_lists: String,
    pub daily_deal: String,
    pub category: String,
    pub browse_history: String,
    pub notifications_registration_issue: String,
    pub exchange_auth: String,
    pub rakuten_token_exchange: String,
    pub device_auth: String,
    pub device_refresh: String,
    pub add_device: String,
    pub get_tests_request: String,
    pub post_analytics_event: String,
    pub user_loyalty_benefits: String,
    pub user_loyalty_membership: String,
    pub redeem_loyalty_points: String,
    pub patch_user_linked_accounts: String,
    pub delete_user_linked_accounts: String,
    pub reading_state: String,
    pub library_metadata: String,
    pub update_accessibility_to_preview: String,
    pub rename_tag: String,
    pub delete_tag: String,
    pub user_currencyconversion: String,
    pub quickbuy_create: String,
    pub audiobook_purchase_withcredit: String,
    pub product_reviews: String,
    pub review: String,
    pub product_recommendations: String,
    pub product_nextread: String,
    pub product_prices: String,
    pub book: String,
    pub audiobook: String,
    pub book_subscription: String,
    pub related_items: String,
    pub featured_list: String,
    pub category_featured_lists: String,
    pub category_products: String,
    pub delete_tag_items: String,
    pub review_sentiment: String,
    pub user_subscription_koboplus: String,
    pub library_prices: String,
    pub library_book: String,
    pub tag_items: String,
    pub quickbuy_checkout: String,
    pub rating: String,
    pub authorproduct_recommendations: String,
    pub external_book: String,
    pub remaining_book_series: String,
    pub audiobook_preview: String,
    pub content_access_book: String,
    pub products: String,
    pub categories: String,
    pub funnel_metrics: String,
    pub deals: String,
    pub configuration_data: String,
    pub assets: String,
    pub affiliaterequest: String,
    pub notebooks: String,

    // ------------------------------------------------------------------
    // Hosts / CDN
    // ------------------------------------------------------------------
    pub image_host: String,
    pub store_host: String,
    pub store_home: String,
    pub social_authorization_host: String,
    pub social_host: String,
    pub reading_services_host: String,
    pub discovery_host: String,
    pub oauth_host: String,
    pub userguide_host: String,
    pub dictionary_host: String,

    // ------------------------------------------------------------------
    // www.kobo.com / authorize.kobo.com web pages
    // ------------------------------------------------------------------
    pub eula_page: String,
    pub password_retrieval_page: String,
    pub store_search: String,
    pub store_top50: String,
    pub store_newreleases: String,
    pub privacy_page: String,
    pub terms_of_sale_page: String,
    pub book_detail_page: String,
    pub book_detail_page_rakuten: String,
    pub book_landing_page: String,
    pub magazine_landing_page: String,
    pub purchase_buy: String,
    pub purchase_buy_templated: String,
    pub love_points_redemption_page: String,
    pub categories_page: String,
    pub redeem_interstitial_page: String,
    pub love_dashboard_page: String,
    pub help_page: String,
    pub image_url_template: String,
    pub image_url_quality_template: String,
    pub overdrive_account: String,
    pub overdrive_library: String,
    pub overdrive_library_finder_host: String,
    pub overdrive_thunder_host: String,
    pub customer_care_live_chat: String,
    pub audiobook_landing_page: String,
    pub audiobook_detail_page: String,
    pub wishlist_page: String,
    pub audiobook_subscription_orange_deal_inclusion_url: String,
    pub giftcard_redeem_url: String,
    pub giftcard_epd_redeem_url: String,
    pub account_page: String,
    pub account_page_rakuten: String,
    pub pocket_link_account_start: String,
    pub client_authd_referral: String,
    pub subs_management_page: String,
    pub subs_landing_page: String,
    pub subs_purchase_buy_templated: String,
    pub subs_plans_page: String,
    pub sign_in_page: String,
    pub more_sign_in_options: String,
    pub registration_page: String,
    pub facebook_sso_page: String,
    pub provider_external_sign_in_page: String,

    /// Per-language URLs for the "free ebooks" landing page, keyed by
    /// upper-case language code (`"EN"`, `"FR"`, `"IT"`, `"NL"`, `"PT"`).
    pub free_books_page: FreeBooksPage,

    pub blackstone_header: BlackstoneHeader,

    // ------------------------------------------------------------------
    // Feature flags (literal "True"/"False" strings; see `kobo_bool` module)
    // ------------------------------------------------------------------
    #[serde(with = "kobo_bool")]
    pub use_one_store: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_superpoints_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_subscriptions_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_onestorelibrary_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_nativeborrow_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_audiobooks_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_audiobooks_subscriptions_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_audiobooks_credit_redemption: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_audiobooks_orange_deal_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_wishlist_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_shelfie_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_redeem_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_dropbox_link_account_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_display_price: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_google_tax: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_googledrive_link_account_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_onedrive_link_account_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub kobo_shopping_cart_enabled: bool,

    #[serde(rename = "kobo_privacyCentre_url")]
    pub kobo_privacy_centre_url: String,

    #[serde(with = "kobo_bool")]
    pub gpb_flow_enabled: bool,
    pub ppx_purchasing_url: String,
    pub createpurchaseifallowed_url: String,
    pub elabel_url: String,
    #[serde(with = "kobo_bool")]
    pub display_parental_controls_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub display_accessibility_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub text_to_speech_region_override: bool,
    #[serde(with = "kobo_bool")]
    pub reflowable_page_cache_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub fixed_layout_page_cache_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub optimus_enabled: bool,
    #[serde(with = "kobo_bool")]
    pub instapaper_enabled: bool,
    pub instapaper_link_account_start: String,
    pub instapaper_env_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FreeBooksPage {
    #[serde(rename = "EN")]
    pub en: String,
    #[serde(rename = "FR")]
    pub fr: String,
    #[serde(rename = "IT")]
    pub it: String,
    #[serde(rename = "NL")]
    pub nl: String,
    #[serde(rename = "PT")]
    pub pt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BlackstoneHeader {
    pub key: String,
    pub value: String,
}
