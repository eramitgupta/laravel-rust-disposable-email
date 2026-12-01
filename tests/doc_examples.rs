//! Compiles every Rust example in `docs/`, exactly as a reader pastes it, inside the files an
//! application created with `laravel new` already has. `build.rs` extracts the examples. The
//! testing guide's `#[laravel::test]` examples run here against the routes they describe.

#![allow(dead_code, missing_docs, unreachable_pub)]

// An application's library is named `app`, which `#[laravel::test]` and the guides rely on...
extern crate self as app;

mod common;

#[path = "../stubs/disposable_email.rs"]
pub mod stub;

/// The reader's `src/config/`, holding the copied config file.
pub mod config {
    pub use super::stub as disposable_email;
}

/// The reader's `src/testing.rs`, with the `/register` routes the testing guide assumes, and a
/// temporary list folder so the examples write nothing into the package's own `storage/`.
pub mod testing {
    use erag_disposable::disposable_email;
    use laravel::foundation::ApplicationBuilder;
    use laravel::prelude::*;
    use serde_json::{Value, json};

    #[laravel::input]
    #[validate(anyone)]
    #[derive(Debug)]
    pub struct Register {
        #[transform(lowercase)]
        #[validate(bail, required, email, disposable_email())]
        pub email: String,
    }

    pub async fn store(Valid(_input): Valid<Register>) -> Redirect {
        Redirect::back()
    }

    pub async fn store_json(Valid(input): Valid<Register>) -> Json<Value> {
        Json(json!({ "email": input.email }))
    }

    fn web(route: &mut Router) {
        route.post("/register", store);
    }

    fn api(route: &mut Router) {
        route.post("/register", store_json);
    }

    pub fn configure() -> ApplicationBuilder {
        let builder = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(erag_disposable::DisposableEmailServiceProvider);
            });

        crate::common::with_temporary_lists(builder, |_| {}).with_routing(|routing, _| {
            routing.web(web).api(api);
        })
    }

    #[must_use]
    pub fn create() -> Application {
        configure().create()
    }
}

include!(concat!(env!("OUT_DIR"), "/doc_examples.rs"));
