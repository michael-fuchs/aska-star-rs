//! # aska-star-rs
//!
//! Type-safe integration between Askama templates and [datastar.dev](https://datastar.dev) for Axum applications.
//!
//! This library provides a type-safe bridge between Rust backend (using Axum) and datastar.dev frontend
//! through Askama templates. It enables you to build reactive web applications while maintaining type
//! safety throughout your stack.
//!
//! ## Features
//!
//! - Type-safe signal definitions and handling
//! - Askama template helpers for datastar attributes
//! - Server-Sent Events (SSE) integration
//! - Reactive UI components
//!
//! ## Example
//!
//! ```rust
//! use aska_star_rs::signals::SignalDef;
//! use aska_star_rs::attributes::DatastarTemplate;
//!
//! pub const TAB_SIGNAL: SignalDef = SignalDef::new("tab");
//!
//! #[derive(askama::Template)]
//! #[template(path = "example.html")]
//! struct MyTemplate {
//!     active_tab: String,
//! }
//!
//! impl DatastarTemplate for MyTemplate {}
//! ```

pub mod signals;
pub mod attributes;
pub mod sse;
mod component;