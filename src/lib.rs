#![doc = include_str!("../README.md")]

mod commands;
mod config;
pub mod facades;
mod provider;
pub mod rules;
pub mod support;

pub use config::{Config, DEFAULT_REMOTE_URL};
pub use facades::Disposable;
pub use provider::DisposableEmailServiceProvider;
pub use rules::{DisposableEmailRule, disposable_email};
pub use support::{DisposableEmailResult, Source};
