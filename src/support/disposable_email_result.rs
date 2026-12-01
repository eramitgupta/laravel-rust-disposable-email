use std::fmt;

use serde::{Deserialize, Serialize};

/// Where a matched domain came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Source {
    /// The package's built-in list, `built-in`.
    #[serde(rename = "built-in")]
    BuiltIn,
    /// A list file in the `blacklist_file` directory, or a rule's own list, `custom`.
    #[serde(rename = "custom")]
    Custom,
    /// The configured whitelist, `whitelist`.
    #[serde(rename = "whitelist")]
    Whitelist,
}

impl Source {
    /// The source's name: `built-in`, `custom` or `whitelist`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BuiltIn => "built-in",
            Self::Custom => "custom",
            Self::Whitelist => "whitelist",
        }
    }
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The detailed result of a check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisposableEmailResult {
    disposable: bool,
    domain: String,
    matched_domain: Option<String>,
    source: Option<Source>,
}

impl DisposableEmailResult {
    /// A result with every field given.
    #[must_use]
    pub const fn new(disposable: bool, domain: String, matched_domain: Option<String>, source: Option<Source>) -> Self {
        Self {
            disposable,
            domain,
            matched_domain,
            source,
        }
    }

    /// Whether the domain is disposable.
    #[must_use]
    pub const fn disposable(&self) -> bool {
        self.disposable
    }

    /// The checked domain.
    #[must_use]
    pub fn domain(&self) -> &str {
        &self.domain
    }

    /// The list entry that matched: the domain itself or one of its parents.
    #[must_use]
    pub fn matched_domain(&self) -> Option<&str> {
        self.matched_domain.as_deref()
    }

    /// The list the match came from.
    #[must_use]
    pub const fn source(&self) -> Option<Source> {
        self.source
    }

    /// Whether the whitelist matched.
    #[must_use]
    pub fn whitelisted(&self) -> bool {
        self.source == Some(Source::Whitelist)
    }

    /// The result as a JSON object.
    #[must_use]
    pub fn to_array(&self) -> serde_json::Value {
        serde_json::json!({
            "disposable": self.disposable,
            "domain": self.domain,
            "matched_domain": self.matched_domain,
            "source": self.source,
        })
    }
}
