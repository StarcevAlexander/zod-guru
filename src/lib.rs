//! Zod-style schema validation over `serde_json::Value`: string, number,
//! boolean, object and array schemas with length/value bounds, optional
//! fields and typed issue lists carrying paths.
//!
//! ```rust
//! use serde_json::json;
//! use zod_guru::{number, object, string, validate};
//!
//! let user = object()
//!     .field("name", string().min_len(2).build())
//!     .field("age", number().min(0.0).max(150.0).build())
//!     .build();
//! let issues = validate(&user, &json!({"name": "Ada", "age": 36}));
//! assert!(issues.is_empty(), "issues: {issues:?}");
//! ```

use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    pub path: String,
    pub message: String,
}

impl Issue {
    pub fn new(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            message: message.into(),
        }
    }
}

impl std::fmt::Display for Issue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let at = if self.path.is_empty() {
            "<root>"
        } else {
            &self.path
        };
        write!(f, "{at}: {}", self.message)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Schema {
    Any,
    Bool,
    String(StringRules),
    Number(NumberRules),
    Array {
        item: Box<Schema>,
        min_items: Option<usize>,
        max_items: Option<usize>,
    },
    Object {
        fields: Vec<(String, Schema)>,
    },
    Optional(Box<Schema>),
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct StringRules {
    pub min_len: Option<usize>,
    pub max_len: Option<usize>,
    pub containing: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct NumberRules {
    pub min: Option<f64>,
    pub max: Option<f64>,
}

pub struct StringSchema {
    rules: StringRules,
    optional: bool,
}

pub struct NumberSchema {
    rules: NumberRules,
    optional: bool,
}

pub struct BoolSchema {
    optional: bool,
}

pub struct ObjectSchema {
    fields: Vec<(String, Schema)>,
}

pub struct ArraySchema {
    item: Box<Schema>,
    min_items: Option<usize>,
    max_items: Option<usize>,
    optional: bool,
}

pub fn string() -> StringSchema {
    StringSchema {
        rules: StringRules::default(),
        optional: false,
    }
}

pub fn number() -> NumberSchema {
    NumberSchema {
        rules: NumberRules::default(),
        optional: false,
    }
}

pub fn boolean() -> BoolSchema {
    BoolSchema { optional: false }
}

pub fn object() -> ObjectSchema {
    ObjectSchema { fields: Vec::new() }
}

pub fn array_of(item: Schema) -> ArraySchema {
    ArraySchema {
        item: Box::new(item),
        min_items: None,
        max_items: None,
        optional: false,
    }
}

pub fn any() -> Schema {
    Schema::Any
}

impl StringSchema {
    pub fn min_len(mut self, n: usize) -> Self {
        self.rules.min_len = Some(n);
        self
    }

    pub fn max_len(mut self, n: usize) -> Self {
        self.rules.max_len = Some(n);
        self
    }

    pub fn containing(mut self, needle: impl Into<String>) -> Self {
        self.rules.containing = Some(needle.into());
        self
    }

    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    pub fn build(self) -> Schema {
        if self.optional {
            Schema::Optional(Box::new(Schema::String(self.rules)))
        } else {
            Schema::String(self.rules)
        }
    }
}

impl NumberSchema {
    pub fn min(mut self, v: f64) -> Self {
        self.rules.min = Some(v);
        self
    }

    pub fn max(mut self, v: f64) -> Self {
        self.rules.max = Some(v);
        self
    }

    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    pub fn build(self) -> Schema {
        if self.optional {
            Schema::Optional(Box::new(Schema::Number(self.rules)))
        } else {
            Schema::Number(self.rules)
        }
    }
}

impl BoolSchema {
    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    pub fn build(self) -> Schema {
        if self.optional {
            Schema::Optional(Box::new(Schema::Bool))
        } else {
            Schema::Bool
        }
    }
}

impl ObjectSchema {
    pub fn field(mut self, name: impl Into<String>, schema: Schema) -> Self {
        self.fields.push((name.into(), schema));
        self
    }

    pub fn optional_field(mut self, name: impl Into<String>, schema: Schema) -> Self {
        let name = name.into();
        self.fields
            .push((name.clone(), Schema::Optional(Box::new(schema))));
        self
    }

    pub fn build(self) -> Schema {
        Schema::Object {
            fields: self.fields,
        }
    }
}

impl ArraySchema {
    pub fn min_items(mut self, n: usize) -> Self {
        self.min_items = Some(n);
        self
    }

    pub fn max_items(mut self, n: usize) -> Self {
        self.max_items = Some(n);
        self
    }

    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    pub fn build(self) -> Schema {
        let inner = Schema::Array {
            item: self.item,
            min_items: self.min_items,
            max_items: self.max_items,
        };
        if self.optional {
            Schema::Optional(Box::new(inner))
        } else {
            inner
        }
    }
}

fn type_name(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn check_string(value: &str, rules: &StringRules, issues: &mut Vec<Issue>, path: &str) {
    if let Some(min) = rules.min_len
        && value.len() < min
    {
        issues.push(Issue::new(
            path,
            format!("must be at least {min} characters, got {}", value.len()),
        ));
    }
    if let Some(max) = rules.max_len
        && value.len() > max
    {
        issues.push(Issue::new(
            path,
            format!("must be at most {max} characters, got {}", value.len()),
        ));
    }
    if let Some(needle) = &rules.containing
        && !value.contains(needle)
    {
        issues.push(Issue::new(path, format!("must contain {needle:?}")));
    }
}

fn check_number(value: f64, rules: &NumberRules, issues: &mut Vec<Issue>, path: &str) {
    if let Some(min) = rules.min
        && value < min
    {
        issues.push(Issue::new(
            path,
            format!("must be at least {min}, got {value}"),
        ));
    }
    if let Some(max) = rules.max
        && value > max
    {
        issues.push(Issue::new(
            path,
            format!("must be at most {max}, got {value}"),
        ));
    }
}

fn validate_value(schema: &Schema, value: &Value, path: &str, issues: &mut Vec<Issue>) {
    match schema {
        Schema::Optional(inner) => match value {
            Value::Null => {}
            present => validate_value(inner, present, path, issues),
        },
        Schema::Any => {}
        Schema::Bool => {
            if !value.is_boolean() {
                issues.push(Issue::new(
                    path,
                    format!("expected boolean, got {}", type_name(value)),
                ));
            }
        }
        Schema::String(rules) => match value.as_str() {
            Some(s) => check_string(s, rules, issues, path),
            None => issues.push(Issue::new(
                path,
                format!("expected string, got {}", type_name(value)),
            )),
        },
        Schema::Number(rules) => match value.as_f64() {
            Some(n) => check_number(n, rules, issues, path),
            None => issues.push(Issue::new(
                path,
                format!("expected number, got {}", type_name(value)),
            )),
        },
        Schema::Array {
            item,
            min_items,
            max_items,
        } => match value.as_array() {
            Some(items) => {
                if let Some(min) = *min_items
                    && items.len() < min
                {
                    issues.push(Issue::new(
                        path,
                        format!("must have at least {min} items, got {}", items.len()),
                    ));
                }
                if let Some(max) = *max_items
                    && items.len() > max
                {
                    issues.push(Issue::new(
                        path,
                        format!("must have at most {max} items, got {}", items.len()),
                    ));
                }
                for (i, item_value) in items.iter().enumerate() {
                    let item_path = format!("{path}[{i}]");
                    validate_value(item, item_value, &item_path, issues);
                }
            }
            None => issues.push(Issue::new(
                path,
                format!("expected array, got {}", type_name(value)),
            )),
        },
        Schema::Object { fields } => match value.as_object() {
            Some(map) => {
                for (field_name, field_schema) in fields {
                    let field_path = if path.is_empty() {
                        field_name.clone()
                    } else {
                        format!("{path}.{field_name}")
                    };
                    match map.get(field_name) {
                        Some(field_value) => {
                            validate_value(field_schema, field_value, &field_path, issues)
                        }
                        None if !matches!(field_schema, Schema::Optional(_)) => {
                            issues.push(Issue::new(field_path, "missing required field"))
                        }
                        None => {}
                    }
                }
            }
            None => issues.push(Issue::new(
                path,
                format!("expected object, got {}", type_name(value)),
            )),
        },
    }
}

pub fn validate(schema: &Schema, value: &Value) -> Vec<Issue> {
    let mut issues = Vec::new();
    validate_value(schema, value, "", &mut issues);
    issues
}

pub fn check(schema: &Schema, value: &Value) -> Result<(), Vec<Issue>> {
    let issues = validate(schema, value);
    if issues.is_empty() {
        Ok(())
    } else {
        Err(issues)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn string_schema_checks() {
        let schema = string().min_len(2).max_len(5).build();
        assert!(validate(&schema, &json!("abc")).is_empty());
        let issues = validate(&schema, &json!("a"));
        assert_eq!(issues.len(), 1);
        let issues = validate(&schema, &json!(42));
        assert!(issues[0].message.contains("expected string"));
    }

    #[test]
    fn number_bounds() {
        let schema = number().min(1.0).max(10.0).build();
        assert!(validate(&schema, &json!(5)).is_empty());
        assert_eq!(validate(&schema, &json!(0)).len(), 1);
        assert_eq!(validate(&schema, &json!(11)).len(), 1);
        assert_eq!(validate(&schema, &json!("5")).len(), 1);
    }

    #[test]
    fn optional_field_absent_ok_present_checked() {
        let schema = object()
            .field("id", number().build())
            .optional_field("bio", string().min_len(2).build())
            .build();
        assert!(validate(&schema, &json!({"id": 1})).is_empty());
        let issues = validate(&schema, &json!({"id": 1, "bio": "x"}));
        assert_eq!(issues.len(), 1);
        assert!(issues[0].path.contains("bio"));
    }

    #[test]
    fn missing_required_field_is_reported() {
        let schema = object().field("id", number().build()).build();
        let issues = validate(&schema, &json!({}));
        assert_eq!(issues.len(), 1);
        assert!(issues[0].message.contains("missing required field"));
    }

    #[test]
    fn nested_paths_reported() {
        let schema = object()
            .field("address", object().field("city", string().build()).build())
            .build();
        let issues = validate(&schema, &json!({"address": {"city": 42}}));
        assert_eq!(issues.len(), 1);
        assert!(issues[0].path.contains("address.city"));
    }

    #[test]
    fn array_validation_with_paths() {
        let schema = object()
            .field(
                "tags",
                array_of(string().min_len(2).build()).min_items(1).build(),
            )
            .build();
        let issues = validate(&schema, &json!({"tags": ["ok", "x"]}));
        assert_eq!(issues.len(), 1);
        assert!(issues[0].path.contains("tags[1]"));
        let empty = validate(&schema, &json!({"tags": []}));
        assert!(empty.iter().any(|i| i.message.contains("at least 1")));
    }

    #[test]
    fn bool_any_containing() {
        let schema = boolean().build();
        assert!(validate(&schema, &json!(true)).is_empty());
        assert_eq!(validate(&schema, &json!("yes")).len(), 1);
        assert!(validate(&any(), &json!({"whatever": [1, 2]})).is_empty());
        let with_needle = string().containing("guru").build();
        assert!(validate(&with_needle, &json!("telegram-guru")).is_empty());
        assert_eq!(validate(&with_needle, &json!("plain")).len(), 1);
    }

    #[test]
    fn check_returns_result() {
        let schema = string().build();
        assert!(check(&schema, &json!("ok")).is_ok());
        assert!(check(&schema, &json!(1)).is_err());
    }

    #[test]
    fn issue_display_shows_path() {
        let issue = Issue::new("user.name", "too short");
        assert_eq!(issue.to_string(), "user.name: too short");
    }
}
