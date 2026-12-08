use laravel_rust_umami::{UmamiSettings, script};

#[test]
fn renders_the_script_with_its_options() {
    let settings = UmamiSettings {
        website_id: Some("abc-123".into()),
        host_url: Some("https://events.example.com".into()),
        tag: Some("blog".into()),
        exclude_hash: true,
        ..UmamiSettings::default()
    };
    assert_eq!(
        script(&settings, Some("n")),
        r#"<script nonce="n" async defer data-website-id="abc-123" src="https://cloud.umami.is/script.js" data-host-url="https://events.example.com" data-tag="blog" data-auto-track="true" data-exclude-search="false" data-exclude-hash="true"></script>"#
    );
}

#[test]
fn renders_nothing_without_a_website_id() {
    assert_eq!(script(&UmamiSettings::default(), None), "");
}
