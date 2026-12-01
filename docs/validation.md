---
title: Validation
weight: 4
---

# Validation

- [Introduction](#introduction)
- [Validation quickstart](#validation-quickstart)
    - [Defining the input](#defining-the-input)
    - [Writing the handler](#writing-the-handler)
- [Rule order and `bail`](#rule-order-and-bail)
- [What the rule checks](#what-the-rule-checks)
- [Custom labels and messages](#custom-labels-and-messages)
- [Blocking only your own domains](#blocking-only-your-own-domains)
- [Adding the rule in code](#adding-the-rule-in-code)
    - [Request rules](#request-rules)
    - [Rules built at runtime](#rules-built-at-runtime)
- [Lists and nested fields](#lists-and-nested-fields)
- [What the user sees](#what-the-user-sees)
    - [Browser forms](#browser-forms)
    - [Inertia pages](#inertia-pages)
    - [JSON requests](#json-requests)

## Introduction

The validation rule is how most applications use the package. In Laravel for Rust, rules are attributes on the input struct, and the package's rule is a function call: `disposable_email()`.

## Validation quickstart

### Defining the input

Describe the form's input as a struct and put the rule on the email field:

```rust
use erag_disposable::disposable_email;
use laravel::prelude::*;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(bail, required, email, disposable_email())]
    pub email: String,
}
```

- `#[laravel::input]` lets the struct be read from a request and validated.
- `#[validate(anyone)]` says who may submit it. Use `authenticated` or a policy for signed-in forms.
- `#[transform(lowercase)]` lowercases the email before the rules run, so `Taylor@Example.COM` is stored as `taylor@example.com`.

The parentheses after `disposable_email` are required. Without them, the derive reads `disposable_email` as the name of a built-in rule and fails to compile with ``validation rule `disposable_email` doesn't exist``.

### Writing the handler

Take the input with `Valid`:

```rust continue
pub async fn store(Valid(input): Valid<Register>) -> String {
    format!("Welcome, {}!", input.email)
}
```

The handler runs only when every rule passes. When the email is disposable, the framework answers for you, as [what the user sees](#what-the-user-sees) shows, and the handler never runs.

## Rule order and `bail`

Rules run in the order you write them. `bail` stops at a field's first failure, so the user sees one message at a time:

```rust
use erag_disposable::disposable_email;
use laravel::prelude::*;
#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(bail, required, email, disposable_email())]
    pub email: String,
}
```

- `required` comes first, because the package rule, like every custom rule, skips missing and blank values.
- `email` comes next, so a malformed address gets the framework's "must be a valid email address" message.
- `disposable_email()` comes last and only sees well-formed addresses.

Without `bail`, a value such as `not-an-email` gets both the `email` message and the package's own `@` message.

## What the rule checks

The rule checks a value in this order:

1. The value is trimmed and lowercased. A value without `@` fails with `The :attribute must contain an "@" symbol.`
2. A whitelisted domain passes.
3. A domain on the built-in list or in a list file fails with `The :attribute belongs to an unauthorized email provider.` A subdomain of a listed domain fails too, unless [subdomain blocking](custom-lists.md#subdomain-blocking) is off.

`:attribute` is the field's name, such as `email`, or its label.

## Custom labels and messages

The rule's messages follow the framework's usual settings. `label` changes the name in the message, and `.message(...)` replaces the message:

```rust
use erag_disposable::disposable_email;
use laravel::prelude::*;
#[laravel::input]
#[validate(anyone)]
pub struct Invite {
    // "The work email belongs to an unauthorized email provider."
    #[validate(bail, required, email, disposable_email(), label = "work email")]
    pub email: String,
    // "Please use a permanent backup email."
    #[validate(email, disposable_email().message("Please use a permanent :attribute."), label = "backup email")]
    pub backup_email: Option<String>,
}
```

A custom message replaces both of the rule's messages, the missing `@` and the disposable domain.

## Blocking only your own domains

`DisposableEmailRule::only` blocks the domains you give it instead of the package's lists. The whitelist and subdomain blocking still apply:

```rust
use laravel::prelude::*;
use erag_disposable::DisposableEmailRule;

#[laravel::input]
#[validate(anyone)]
pub struct Quote {
    #[validate(bail, required, email, DisposableEmailRule::only(["competitor.com", "rival.test"]))]
    pub email: String,
}
```

An empty list means the package's lists.

## Adding the rule in code

### Request rules

To decide a field's rules at request time, implement `ValidatesRequest` yourself instead of writing `#[validate(anyone)]`. Its `rules` function receives the declared rules and returns them, with yours added after:

```rust
use erag_disposable::disposable_email;
use laravel::http::Request;
use laravel::validation::{Rule, Rules, Validate, ValidatesRequest};

#[derive(serde::Deserialize, Validate)]
pub struct Subscribe {
    #[validate(bail, required, email)]
    pub email: String,
}

impl ValidatesRequest for Subscribe {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(rules.field("email", [Rule::custom(disposable_email())]))
    }
}
```

### Rules built at runtime

`Rules` builds a set of rules without a struct. `Disposable::rule()` and `Disposable::make()` return the same rule as `disposable_email()`:

```rust async
use erag_disposable::Disposable;
use laravel::validation::{Rule, Rules, ValidationError};

let rules = Rules::new().field("email", [Rule::bail(), Rule::required(), Rule::email(), Rule::custom(Disposable::rule())]);

let input = serde_json::from_value(serde_json::json!({ "email": "not-an-email" }))?;

if let Err(ValidationError::Invalid(errors)) = rules.validate(&input).await {
    println!("{:?}", errors.errors()["email"]);
}
```

## Lists and nested fields

`each(...)` applies rules to every item of a list, and a nested struct applies its own rules:

```rust
use erag_disposable::disposable_email;
use laravel::prelude::*;
use laravel::validation::Validate;

#[derive(serde::Deserialize, Validate)]
pub struct Contact {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(bail, required, email, disposable_email())]
    pub email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct InviteTeam {
    #[validate(each(email, disposable_email()))]
    pub emails: Vec<String>,
    pub owner: Contact,
}
```

Errors are keyed by the item's path, such as `emails.2` or `owner.email`, and `:attribute` names the item, such as `emails.2`.

## What the user sees

### Browser forms

When a browser form fails, the framework redirects back to the form with the errors in the session and the submitted input kept, like Laravel's `back()->withErrors()`. Nothing extra is needed in the handler.

### Inertia pages

In an Inertia application, the errors arrive in the page's `errors` prop. With Inertia's `<Form>` component:

```tsx
import { Form } from '@inertiajs/react';

export default function Register() {
    return (
        <Form action="/register" method="post">
            {({ errors }) => (
                <>
                    <input name="email" type="email" />
                    {errors.email && <p>{errors.email}</p>}
                    <button type="submit">Register</button>
                </>
            )}
        </Form>
    );
}
```

To show a success message, flash it from the handler and read it from `usePage().flash`:

```rust
use erag_disposable::disposable_email;
use laravel::prelude::*;
#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(bail, required, email, disposable_email())]
    pub email: String,
}
use laravel::inertia;

pub async fn store(Valid(input): Valid<Register>) -> laravel::Result<Redirect> {
    inertia::flash("success", format!("Email is allowed: {}", input.email))?;

    Ok(Redirect::back())
}
```

### JSON requests

A request that accepts JSON gets a `422` response:

```json
{
    "message": "The email belongs to an unauthorized email provider.",
    "errors": {
        "email": ["The email belongs to an unauthorized email provider."]
    }
}
```

---

[← Previous: Configuration](configuration.md) · [Next: Checking emails in code →](checking-in-code.md)
