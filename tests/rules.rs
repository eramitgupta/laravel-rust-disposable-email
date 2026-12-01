//! The validation rule, the derive and the whitelist.

mod common;

use common::{
    MALFORMED_EMAIL, VALID_EMAILS, custom_blacklisted_email, default_blacklisted_email, email_at, fixture_lines,
    whitelisted_email,
};
use erag_disposable::{DisposableEmailRule, disposable_email};
use laravel::Application;
use laravel::validation::{Rule, Rules, Validate, ValidationError};
use serde_json::{Map, Value, json};

const MISSING_AT: &str = "The email must contain an \"@\" symbol.";
const UNAUTHORIZED: &str = "The email belongs to an unauthorized email provider.";

/// The `email` field's messages when validated with `rule`.
async fn messages(rule: DisposableEmailRule, email: impl Into<Value>) -> Vec<String> {
    let mut input = Map::new();
    input.insert("email".to_owned(), email.into());

    match Rules::new().field("email", [Rule::custom(rule)]).validate(&input).await {
        Ok(()) => Vec::new(),
        Err(ValidationError::Invalid(errors)) => errors.errors()["email"].clone(),
        Err(error) => panic!("validation could not run: {error}"),
    }
}

async fn passes(email: &str) -> bool {
    messages(DisposableEmailRule::new(), email).await.is_empty()
}

#[derive(serde::Deserialize, Validate)]
struct Register {
    #[validate(disposable_email())]
    email: String,
}

#[laravel::test(app = common::create)]
async fn validation_passes_with_valid_email_addresses() {
    for email in VALID_EMAILS {
        assert!(passes(email).await, "{email}");
    }
}

#[laravel::test(app = common::create)]
async fn validation_fails_with_default_blacklisted_domains() {
    for domain in fixture_lines("github_disposable_email.txt") {
        assert!(!passes(&email_at(&domain)).await, "{domain}");
    }
}

#[laravel::test(app = common::create)]
async fn validation_fails_with_custom_main_blacklist_domains() {
    for domain in fixture_lines("blacklist/main_blacklist.txt") {
        assert!(!passes(&email_at(&domain)).await, "{domain}");
    }
}

#[laravel::test(app = common::create)]
async fn validation_fails_with_malformed_email() {
    assert_eq!(
        messages(DisposableEmailRule::new(), MALFORMED_EMAIL).await,
        [MISSING_AT]
    );
}

#[laravel::test(app = common::create)]
async fn validation_passes_with_whitelisted_domains() {
    for domain in fixture_lines("whitelist/main_whitelist.txt") {
        assert!(passes(&email_at(&domain)).await, "{domain}");
    }
}

#[laravel::test(app = common::create)]
async fn disposable_emails_fail_with_the_unauthorized_provider_message() {
    assert_eq!(
        messages(DisposableEmailRule::new(), custom_blacklisted_email()).await,
        [UNAUTHORIZED]
    );
    assert_eq!(messages(DisposableEmailRule::new(), json!(123)).await, [MISSING_AT]);
}

fn blocking_subdomains() -> Application {
    common::configure()
        .with_env("DISPOSABLE_EMAIL_BLOCK_SUBDOMAINS", "true")
        .create()
}

fn exact_domains_only() -> Application {
    common::configure()
        .with_env("DISPOSABLE_EMAIL_BLOCK_SUBDOMAINS", "false")
        .create()
}

fn subdomain_emails() -> (String, String) {
    let email = email_at(&fixture_lines("blacklist/blacklist_subdomain.txt")[0]);
    let email_with_subdomain = email.replace('@', "@mail.");
    (email, email_with_subdomain)
}

#[laravel::test(app = blocking_subdomains)]
async fn can_block_subdomains_according_to_configuration() {
    let (email, email_with_subdomain) = subdomain_emails();

    assert!(!passes(&email).await);
    assert!(!passes(&email_with_subdomain).await);
}

#[laravel::test(app = exact_domains_only)]
async fn can_allow_subdomains_according_to_configuration() {
    let (email, email_with_subdomain) = subdomain_emails();

    assert!(!passes(&email).await);
    assert!(passes(&email_with_subdomain).await);
}

#[laravel::test(app = common::create)]
async fn validator_rule_disposable_email() {
    for (email, should_fail) in [
        (whitelisted_email(), false),
        (VALID_EMAILS[0].to_owned(), false),
        (default_blacklisted_email(), true),
        (custom_blacklisted_email(), true),
        (MALFORMED_EMAIL.to_owned(), true),
    ] {
        let fails = Register { email: email.clone() }.validate().await.is_err();
        assert_eq!(fails, should_fail, "{email}");
    }
}

fn whitelisting_a_blacklisted_domain() -> Application {
    common::configure()
        .with_env("DISPOSABLE_EMAIL_WHITELIST", custom_blacklisted_email())
        .create()
}

fn without_a_whitelist() -> Application {
    common::configure().with_env("DISPOSABLE_EMAIL_WHITELIST", "").create()
}

#[laravel::test(app = whitelisting_a_blacklisted_domain)]
async fn whitelist_has_precedence_over_blacklist() {
    assert!(passes(&custom_blacklisted_email()).await);
}

#[laravel::test(app = without_a_whitelist)]
async fn a_blacklisted_domain_fails_without_a_whitelist() {
    assert!(!passes(&custom_blacklisted_email()).await);
}

#[laravel::test(app = common::create)]
async fn a_rule_with_its_own_domains_blocks_only_those() {
    let rule = || DisposableEmailRule::only(["competitor.test"]);

    assert_eq!(messages(rule(), "person@competitor.test").await, [UNAUTHORIZED]);
    assert_eq!(messages(rule(), "person@mail.competitor.test").await, [UNAUTHORIZED]);
    assert_eq!(messages(rule(), custom_blacklisted_email()).await, Vec::<String>::new());

    let whitelisted = fixture_lines("whitelist/main_whitelist.txt")[0].clone();
    assert_eq!(
        messages(DisposableEmailRule::only([whitelisted]), whitelisted_email()).await,
        Vec::<String>::new()
    );
}

#[derive(serde::Deserialize, Validate)]
struct LabelledRegister {
    #[validate(disposable_email(), label = "work email")]
    email: String,
}

#[derive(serde::Deserialize, Validate)]
struct CustomMessageRegister {
    #[validate(disposable_email().message("Please use a permanent :attribute."))]
    email: String,
}

fn field_errors(result: Result<(), ValidationError>) -> Vec<String> {
    match result {
        Ok(()) => Vec::new(),
        Err(ValidationError::Invalid(errors)) => errors.errors()["email"].clone(),
        Err(error) => panic!("validation could not run: {error}"),
    }
}

#[laravel::test(app = common::create)]
async fn the_field_label_fills_the_attribute_placeholder() {
    let disposable = LabelledRegister {
        email: custom_blacklisted_email(),
    };
    let malformed = LabelledRegister {
        email: MALFORMED_EMAIL.to_owned(),
    };

    assert_eq!(
        field_errors(disposable.validate().await),
        ["The work email belongs to an unauthorized email provider."]
    );
    assert_eq!(
        field_errors(malformed.validate().await),
        ["The work email must contain an \"@\" symbol."]
    );
}

#[laravel::test(app = common::create)]
async fn a_custom_message_replaces_both_default_messages() {
    let disposable = CustomMessageRegister {
        email: custom_blacklisted_email(),
    };
    let malformed = CustomMessageRegister {
        email: MALFORMED_EMAIL.to_owned(),
    };
    let valid = CustomMessageRegister {
        email: VALID_EMAILS[0].to_owned(),
    };

    assert_eq!(
        field_errors(disposable.validate().await),
        ["Please use a permanent email."]
    );
    assert_eq!(
        field_errors(malformed.validate().await),
        ["Please use a permanent email."]
    );
    assert_eq!(field_errors(valid.validate().await), Vec::<String>::new());
}
