//! The support types: domains, the built-in list, the response parser and the domain matcher.

mod common;

use common::is_valid_domain;
use erag_disposable::support::{Domain, Email, Matcher, ResponseParser};
use indexmap::IndexMap;

#[laravel::test]
fn normalizes_email_and_domain_values() {
    assert_eq!(Domain::normalize(" User@Example.COM "), "example.com");
    assert_eq!(Domain::normalize("EXAMPLE.COM"), "example.com");
    assert_eq!(Domain::normalize("invalid"), "");
}

#[laravel::test]
fn rejects_malformed_domains() {
    let long_label = format!("{}.com", "a".repeat(64));
    let long_domain = format!("{}com", "a.".repeat(126));

    for domain in [
        "-example.com",
        "example-.com",
        "example..com",
        ".example.com",
        &long_label,
        &long_domain,
    ] {
        assert!(!Domain::is_valid(domain), "{domain}");
        assert_eq!(Domain::normalize(domain), "", "{domain}");
    }
}

#[laravel::test]
fn rejects_domains_with_a_trailing_newline() {
    assert!(!Domain::is_valid("example.com\n"));
}

#[laravel::test]
fn accepts_valid_domains_at_supported_boundaries() {
    let long_label = format!("{}.com", "a".repeat(63));

    for domain in ["mail-service.example.com", &long_label] {
        assert!(Domain::is_valid(domain), "{domain}");
        assert_eq!(Domain::normalize(domain), domain);
    }
}

#[laravel::test]
fn matches_exact_domains_and_optional_parent_domains() {
    let domains = IndexMap::from([("example.com".to_owned(), "custom")]);

    assert_eq!(
        Matcher::find("example.com", &domains, true).as_deref(),
        Some("example.com")
    );
    assert_eq!(
        Matcher::find("mail.example.com", &domains, true).as_deref(),
        Some("example.com")
    );
    assert_eq!(Matcher::find("mail.example.com", &domains, false), None);
}

#[laravel::test]
fn all_built_in_domains_entries_are_valid_domains() {
    assert_eq!(Email::domains().len(), 3_759);

    for domain in Email::domains() {
        assert!(is_valid_domain(domain), "{domain}");
    }
}

#[laravel::test]
fn parses_normalized_domains_from_text() {
    let input = "Example.COM\nuser@test.dev\ninvalid\nexample.com\n";

    assert_eq!(ResponseParser::parse(input), ["example.com", "test.dev"]);
}

#[laravel::test]
fn parses_normalized_domains_from_nested_json() {
    let input = serde_json::json!(["Example.COM", ["user@test.dev", "invalid"]]).to_string();

    assert_eq!(ResponseParser::parse(&input), ["example.com", "test.dev"]);
}

#[laravel::test]
fn to_be_valid_domain_detects_valid_domains() {
    for domain in ["foo.com", "foo.bar.com", "123-foobar.com", "xn--i-7iq.ws"] {
        assert!(is_valid_domain(domain), "{domain}");
    }
}

#[laravel::test]
fn to_be_valid_domain_detects_invalid_domains() {
    for domain in [
        "",
        "foobar",
        "example.com ",
        "'example.com'",
        "example.com'",
        "-example.com",
        "http://example.com",
    ] {
        assert!(!is_valid_domain(domain), "{domain:?}");
    }
}
