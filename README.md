![Laravel Rust Umami](banners/laravel-rust-umami.png)

# Laravel Rust Umami

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-umami?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-umami/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-umami/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-umami/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-umami?style=flat-square)](LICENSE.md)

[Umami Analytics script](https://umami.is) for [Laravel for Rust](https://laravel.com/rust), with its settings stored in the database: change them without a deploy.

Rust port of [jeffersongoncalves/laravel-umami](https://github.com/jeffersongoncalves/laravel-umami). The settings live in the same `settings` rows (group `umami`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-umami = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

```rust
use laravel_rust_umami::UmamiSettings;

laravel_rust_settings::save(&UmamiSettings {
    website_id: Some("94db1cb1-74f4-4a40-ad6c-962362670409".into()),
    ..UmamiSettings::default()
})
.await?;

// in your layout's <head>; "" without a website ID
let umami = laravel_rust_umami::render().await?;
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, nonce)` renders from given settings.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `website_id` | `None` | Website ID. Empty renders nothing. |
| `host_analytics` | `https://cloud.umami.is` | Where `script.js` is served from. |
| `host_url` | `None` | `data-host-url`: where events are sent. |
| `auto_track` | `true` | `data-auto-track`. |
| `domains` | `None` | `data-domains`: only track on these. |
| `tag` | `None` | `data-tag`. |
| `exclude_search` | `false` | `data-exclude-search`. |
| `exclude_hash` | `false` | `data-exclude-hash`. |

Missing rows read as the defaults above (the PHP settings migration's values).

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
