//! The package's support types: the lists, the checks and the results.

mod cache;
mod checker;
mod disposable_email_result;
mod domain;
mod email;
mod email_domains;
mod matcher;
mod response_parser;
mod source_map;
mod stats;
mod url_list;

pub use cache::Cache;
pub use checker::Checker;
pub use disposable_email_result::{DisposableEmailResult, Source};
pub use domain::Domain;
pub use email::Email;
pub use matcher::Matcher;
pub use response_parser::ResponseParser;
pub use source_map::SourceMap;
pub use stats::Stats;
pub use url_list::UrlList;

pub(crate) use domain::TRIM_CHARS;
pub(crate) use source_map::{list_disk, parent_disk};
pub(crate) use stats::number_format;
