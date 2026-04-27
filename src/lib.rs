// Copyright 2026 Mahmoud Harmouch.
//
// Licensed under the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! # arc-agi-rs
//!
//! A pure-Rust client library for the [ARC-AGI-3](https://three.arcprize.org) REST API.
//!
//! This crate mirrors the Python `arc_agi` package and exposes an idiomatic
//! Rust API alongside optional Python and Node.js bindings (via the `python`
//! and `node` Cargo features).
//!
//! ## Crate Layout
//!
//! | Module | Description |
//! |--------|-------------|
//! | [`client`] | [`client::Client`] - the main HTTP client |
//! | [`models`] | Domain types: [`models::EnvironmentInfo`], [`models::FrameData`], etc. |
//! | [`params`] | Fluent builders: [`params::ClientConfig`], [`params::ScorecardParams`], etc. |
//! | [`response`] | API response types: [`response::EnvironmentScorecard`], etc. |
//! | [`error`] | [`error::ArcAgiError`] and [`error::ApiError`] |
//!
//! ## Quick Start
//!
//! ```rust
//! use arc_agi_rs::client::Client;
//! use arc_agi_rs::params::MakeParams;
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     if std::env::var("ARC_API_KEY").is_err() { return Ok(()); }
//!     let client = Client::builder().cookie_store(true).build()?;
//!     let card_id = client.open_scorecard(None).await?;
//!     let envs = client.list_environments().await?;
//!     let game_id = envs.first().map(|e| &e.game_id).expect("no envs");
//!     let frame = client.reset(MakeParams::new(game_id, &card_id)).await?;
//!     println!("GUID: {:?}", frame.guid);
//!     Ok(())
//! }
//! ```
//!
//! ## Feature Flags
//!
//! | Feature  | Description |
//! |----------|-------------|
//! | `python` | Python extension module via `pyo3` |
//! | `node`   | Node.js native add-on via `napi-derive` |
//!
//! ## See Also
//!
//! - [ARC-AGI-3 Reference](https://arcprize.org/arc-agi/3)

#![doc(
    html_logo_url = "https://raw.githubusercontent.com/wiseaidotdev/arc-agi-rs/refs/heads/main/assets/logo.png",
    html_favicon_url = "https://raw.githubusercontent.com/wiseaidotdev/arc-agi-rs/refs/heads/main/assets/favicon.png"
)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![doc = include_str!("../README.md")]
#![doc = include_str!("../RUST.md")]

pub mod client;
pub mod error;
pub mod models;
pub mod params;
pub mod response;
pub mod scorecard;

#[cfg(feature = "python")]
pub mod python;

#[cfg(all(feature = "node", not(feature = "native-binary")))]
pub mod node;

pub use error::ArcAgiError;
pub use serde_json;

pub type Result<T> = std::result::Result<T, ArcAgiError>;

#[cfg(feature = "python")]
use pyo3::prelude::*;

#[cfg(feature = "python")]
#[pymodule]
fn _arc_agi_rs(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    python::register_python_module(py, m)
}

// Copyright 2026 Mahmoud Harmouch.
//
// Licensed under the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.
