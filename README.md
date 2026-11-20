> **DEPRECATED:** this crate has been renamed to [`zod-guru`](https://crates.io/crates/zod-guru). New code should depend on `zod-guru`.

# zodguru

**zod-style schema validation for Rust** — composable schema builders that validate `serde_json::Value` and report EVERY issue with its full path, zero dependencies beyond serde_json.

For TypeScript/JavaScript developers who miss [zod](https://zod.dev)'s composable validation when handling untyped JSON in Rust (webhooks, config files, third-party API payloads).

## Usage

```rust
use zodguru::{number, object, string, check};
use serde_json::json;

let user_schema = object()
    .field("name", string().min_len(2).max_len(50).build())
    .field("age", number().min(0.0).max(150.0).build())
    .optional_field("bio", string().max_len(200).build())
    .field(
        "address",
        object().field("city", string().build()).build(),
    )
    .build();

let payload = json!({
    "name": "I",
    "address": {"city": 42}
});

match check(&user_schema, &payload) {
    Err(issues) => {
        for issue in issues {
            println!("{issue}"); // "name: must be at least 2 characters, got 1"
                                 // "address.city: expected string, got number"
        }
    }
    Ok(()) => println!("valid"),
}
```

## Schemas

| Builder | Rules |
|---|---|
| `string()` | `min_len`, `max_len`, `containing` |
| `number()` | `min`, `max` |
| `boolean()` | — |
| `array_of(item)` | `min_items`, `max_items` |
| `object()` | `field(name, schema)`, `optional_field(name, schema)` |

Every builder has `.optional()` (field may be absent) and `.build()`. Nested objects and arrays compose freely; all reported issues carry their full path (`address.city`, `tags[1]`).

## License

Licensed under either of MIT or Apache-2.0, at your option.

Name is a tribute to [zod](https://zod.dev); this crate is an independent implementation for Rust with zero dependencies beyond serde_json.
