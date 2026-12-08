//! Umami Analytics script for Laravel for Rust, configured from the database.
//!
//! [`UmamiSettings`] is stored with
//! [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings) in the
//! same `umami` group as the PHP package. [`render`] returns the HTML for your layout.

#[allow(unused_imports)]
use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};

/// HTML-escape text for content and quoted attributes.
#[allow(dead_code)]
fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (Laravel's `Js::from` / `@json` with the HEX flags).
#[allow(dead_code)]
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

#[allow(dead_code)]
fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

/// The `umami` settings group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UmamiSettings {
    /// Website ID. Empty = no script.
    pub website_id: Option<String>,
    /// Where `script.js` is served from.
    pub host_analytics: String,
    /// `data-host-url`: where events are sent, when not `host_analytics`.
    pub host_url: Option<String>,
    pub auto_track: bool,
    /// `data-domains`: only track on these (comma-separated).
    pub domains: Option<String>,
    /// `data-tag`.
    pub tag: Option<String>,
    pub exclude_search: bool,
    pub exclude_hash: bool,
}

impl Default for UmamiSettings {
    fn default() -> Self {
        Self {
            website_id: None,
            host_analytics: "https://cloud.umami.is".into(),
            host_url: None,
            auto_track: true,
            domains: None,
            tag: None,
            exclude_search: false,
            exclude_hash: false,
        }
    }
}

impl Settings for UmamiSettings {
    const GROUP: &'static str = "umami";
}

/// The Umami `<script>`, or `""` without a website ID.
#[must_use]
pub fn script(settings: &UmamiSettings, nonce: Option<&str>) -> String {
    let Some(id) = settings.website_id.as_deref().filter(|id| !id.is_empty()) else {
        return String::new();
    };
    let mut optional = String::new();
    for (name, value) in [
        ("host-url", &settings.host_url),
        ("domains", &settings.domains),
        ("tag", &settings.tag),
    ] {
        if let Some(value) = value.as_deref().filter(|value| !value.is_empty()) {
            optional.push_str(&format!(" data-{name}=\"{}\"", e(value)));
        }
    }
    format!(
        r#"<script{} async defer data-website-id="{}" src="{}/script.js"{optional} data-auto-track="{}" data-exclude-search="{}" data-exclude-hash="{}"></script>"#,
        nonce_attribute(nonce),
        e(id),
        e(&settings.host_analytics),
        settings.auto_track,
        settings.exclude_search,
        settings.exclude_hash
    )
}

/// [`script`] with the stored settings and the request's CSP nonce
/// (`laravel::view::csp_nonce`, set by e.g. laravel-rust-security-headers).
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render() -> laravel::Result<String> {
    let settings = laravel_rust_settings::get::<UmamiSettings>().await?;
    Ok(script(&settings, laravel::view::csp_nonce().as_deref()))
}
