/// Cleans the configured remote URLs.
#[derive(Clone, Copy, Debug, Default)]
pub struct UrlList;

impl UrlList {
    /// The trimmed, valid and unique URLs, in their order.
    #[must_use]
    #[allow(
        clippy::should_implement_trait,
        reason = "`UrlList::from` takes the raw configured value, not a `UrlList`"
    )]
    pub fn from(value: &[String]) -> Vec<String> {
        let mut urls: Vec<String> = Vec::new();

        for url in value.iter().map(|url| url.trim()) {
            let valid = url::Url::parse(url).is_ok_and(|parsed| parsed.has_host());

            if valid && !urls.iter().any(|known| known == url) {
                urls.push(url.to_owned());
            }
        }

        urls
    }
}
