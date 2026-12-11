//! The parser of the field mini-language from docs/06-cli.md §2.
//!
//! ```text
//! name:string#            text, indexed
//! volume:u8@lww           a number, conflicts resolved by LWW
//! notes:text@crdt         a CRDT field
//! tags:string[]@union     a list, conflicts resolved by set union
//! kind:enum(a,b,c)        an enum
//! ref:belongs_to(Project) a foreign key
//! secret:string!          sensitive
//! name:string?            optional
//! ```
//!
//! Grammar: `name ":" type [ "[]" ] [ "@" strategy ] flags*`, where `flags` are
//! `?` (optional), `#` (indexed) and `!` (sensitive) in any order. The parser
//! lives in `striga-contract` rather than in the CLI, because the same
//! spelling is accepted by the generators called over MCP
//! (docs/11-automation.md §7).

use crate::error::{ContractError, Result};
use crate::field::{Field, FieldType, SyncStrategy};
use crate::naming;

/// Parses one field specification.
pub fn parse_field(spec: &str) -> Result<Field> {
    let spec = spec.trim();
    if spec.is_empty() {
        return Err(ContractError::EmptyFieldSpec);
    }

    let (name, rest) = spec
        .split_once(':')
        .ok_or_else(|| ContractError::MissingFieldType {
            spec: spec.to_string(),
        })?;
    let name = name.trim();
    if !naming::is_snake_ident(name) {
        return Err(ContractError::InvalidFieldName {
            name: name.to_string(),
        });
    }

    // The flags come off the end before we touch the type: `enum(a,b)?` has its
    // flag after the parenthesis, so the order is unambiguous.
    let mut body = rest.trim();
    let mut optional = false;
    let mut indexed = false;
    let mut sensitive = false;
    while let Some(last) = body.chars().last() {
        match last {
            '?' => optional = true,
            '#' => indexed = true,
            '!' => sensitive = true,
            _ => break,
        }
        body = &body[..body.len() - last.len_utf8()];
    }

    // The sync strategy — only outside the parentheses, because `enum(a,b)`
    // contains no `@`, while `belongs_to(X)@lww` is valid.
    let (type_part, strategy) = match split_strategy(body) {
        Some((ty, token)) => {
            let strategy =
                SyncStrategy::parse(token).ok_or_else(|| ContractError::UnknownSyncStrategy {
                    spec: spec.to_string(),
                    strategy: token.to_string(),
                })?;
            (ty, strategy)
        }
        None => (body, SyncStrategy::default()),
    };

    let ty = parse_type(type_part.trim(), spec)?;

    let mut field = Field::new(name, ty);
    field.optional = optional;
    field.indexed = indexed;
    field.sensitive = sensitive;
    field.sync = strategy;

    // `belongs_to` always gets an index: a foreign key without an index is a
    // full scan on every `list_*`, and nobody declares that on purpose.
    if matches!(field.ty, FieldType::BelongsTo(_)) {
        field.indexed = true;
    }

    field.validate_sync()?;
    Ok(field)
}

/// Parses a list of field specifications, preserving their order.
pub fn parse_fields<I, S>(specs: I) -> Result<Vec<Field>>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    specs.into_iter().map(|s| parse_field(s.as_ref())).collect()
}

/// Splits `type@strategy` into its parts, ignoring an `@` inside parentheses.
fn split_strategy(body: &str) -> Option<(&str, &str)> {
    let mut depth = 0usize;
    for (idx, ch) in body.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            '@' if depth == 0 => return Some((&body[..idx], &body[idx + 1..])),
            _ => {}
        }
    }
    None
}

fn parse_type(input: &str, spec: &str) -> Result<FieldType> {
    // A list: `string[]`, `u32[]`.
    if let Some(inner) = input.strip_suffix("[]") {
        return Ok(FieldType::List(Box::new(parse_type(inner.trim(), spec)?)));
    }

    let (head, arg) = split_argument(input, spec)?;

    let needs_arg = |ty: &str| -> Result<&str> {
        arg.ok_or_else(|| ContractError::MissingTypeArgument {
            spec: spec.to_string(),
            ty: ty.to_string(),
        })
    };
    let rejects_arg = |ty: &str| -> Result<()> {
        if arg.is_some() {
            return Err(ContractError::UnexpectedTypeArgument {
                spec: spec.to_string(),
                ty: ty.to_string(),
            });
        }
        Ok(())
    };

    let ty = match head {
        "enum" => {
            let raw = needs_arg("enum")?;
            let variants: Vec<String> = raw
                .split(',')
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
                .collect();
            if variants.is_empty() {
                return Err(ContractError::EmptyEnum {
                    spec: spec.to_string(),
                });
            }
            for variant in &variants {
                if !naming::is_snake_ident(variant) && !naming::is_pascal_ident(variant) {
                    return Err(ContractError::InvalidEnumVariant {
                        spec: spec.to_string(),
                        variant: variant.clone(),
                    });
                }
            }
            FieldType::Enum { variants }
        }
        "vector" => {
            let raw = needs_arg("vector")?.trim();
            let dims: u32 = raw.parse().map_err(|_| ContractError::UnknownFieldType {
                spec: spec.to_string(),
                ty: format!("vector({raw})"),
            })?;
            if dims == 0 {
                return Err(ContractError::UnknownFieldType {
                    spec: spec.to_string(),
                    ty: "vector(0)".into(),
                });
            }
            FieldType::Vector { dims }
        }
        "belongs_to" => FieldType::BelongsTo(relation_target(needs_arg("belongs_to")?, spec)?),
        "has_many" => FieldType::HasMany(relation_target(needs_arg("has_many")?, spec)?),
        "id" => FieldType::Id(relation_target(needs_arg("id")?, spec)?),
        scalar => {
            rejects_arg(scalar)?;
            match scalar {
                "string" => FieldType::String,
                "text" => FieldType::Text,
                "bool" => FieldType::Bool,
                "u8" => FieldType::U8,
                "u16" => FieldType::U16,
                "u32" => FieldType::U32,
                "u64" => FieldType::U64,
                "i8" => FieldType::I8,
                "i16" => FieldType::I16,
                "i32" => FieldType::I32,
                "i64" => FieldType::I64,
                "f32" => FieldType::F32,
                "f64" => FieldType::F64,
                "datetime" => FieldType::DateTime,
                "date" => FieldType::Date,
                "uuid" => FieldType::Uuid,
                "json" => FieldType::Json,
                other => {
                    return Err(ContractError::UnknownFieldType {
                        spec: spec.to_string(),
                        ty: other.to_string(),
                    });
                }
            }
        }
    };
    Ok(ty)
}

/// Splits `head(arg)` into `("head", Some("arg"))`.
fn split_argument<'a>(input: &'a str, spec: &str) -> Result<(&'a str, Option<&'a str>)> {
    match input.find('(') {
        None => {
            if input.contains(')') {
                return Err(ContractError::UnclosedParen {
                    spec: spec.to_string(),
                });
            }
            Ok((input, None))
        }
        Some(open) => {
            let closed = input
                .strip_suffix(')')
                .ok_or_else(|| ContractError::UnclosedParen {
                    spec: spec.to_string(),
                })?;
            Ok((input[..open].trim(), Some(&closed[open + 1..])))
        }
    }
}

fn relation_target(raw: &str, spec: &str) -> Result<String> {
    let target = raw.trim();
    if !naming::is_pascal_ident(target) {
        return Err(ContractError::InvalidResourceName {
            name: target.to_string(),
        });
    }
    let _ = spec;
    Ok(target.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::Dialect;

    #[test]
    fn parses_plain_text() {
        let f = parse_field("name:string").unwrap();
        assert_eq!(f.name, "name");
        assert_eq!(f.ty, FieldType::String);
        assert!(!f.optional && !f.indexed && !f.sensitive);
        assert_eq!(f.sync, SyncStrategy::Lww);
    }

    #[test]
    fn parses_flags_in_any_order() {
        let a = parse_field("name:string?#!").unwrap();
        let b = parse_field("name:string!#?").unwrap();
        assert_eq!(a, b);
        assert!(a.optional && a.indexed && a.sensitive);
    }

    #[test]
    fn parses_the_sync_strategy() {
        assert_eq!(
            parse_field("volume:u8@lww").unwrap().sync,
            SyncStrategy::Lww
        );
        assert_eq!(
            parse_field("score:f32@max").unwrap().sync,
            SyncStrategy::Max
        );
        assert_eq!(
            parse_field("notes:text@crdt").unwrap().sync,
            SyncStrategy::CrdtText
        );
        assert_eq!(
            parse_field("tags:string[]@union").unwrap().sync,
            SyncStrategy::SetUnion
        );
    }

    #[test]
    fn parses_a_list() {
        let f = parse_field("tags:string[]").unwrap();
        assert_eq!(f.ty, FieldType::List(Box::new(FieldType::String)));
        assert_eq!(f.ts_type(), "string[]");
    }

    #[test]
    fn parses_an_enum() {
        let f = parse_field("kind:enum(draft,sent,archived)").unwrap();
        assert_eq!(
            f.ty,
            FieldType::Enum {
                variants: vec!["draft".into(), "sent".into(), "archived".into()]
            }
        );
        assert_eq!(f.ty.form_control(), "select");
        assert_eq!(f.ts_type(), "'draft' | 'sent' | 'archived'");
    }

    #[test]
    fn parses_an_enum_with_a_flag_after_the_parenthesis() {
        let f = parse_field("kind:enum(a,b)?").unwrap();
        assert!(f.optional);
        assert!(matches!(f.ty, FieldType::Enum { .. }));
    }

    #[test]
    fn parses_an_embedding_vector() {
        let f = parse_field("embedding:vector(1536)").unwrap();
        assert_eq!(f.ty, FieldType::Vector { dims: 1536 });
        assert_eq!(f.ty.rust_type("embedding"), "Vec<f32>");
        assert_eq!(f.ts_type(), "number[]");
        // The dimension is part of the column type in pgvector, because the database checks it.
        assert_eq!(
            f.ty.sql_column_type(Dialect::Postgres).as_deref(),
            Some("vector(1536)")
        );
        assert_eq!(
            f.ty.sql_column_type(Dialect::Sqlite).as_deref(),
            Some("blob")
        );
        // A vector is not something you type into a form.
        assert_eq!(f.ty.form_control(), "hidden");
    }

    #[test]
    fn rejects_a_vector_without_a_sensible_dimension() {
        assert!(matches!(
            parse_field("e:vector(0)").unwrap_err(),
            ContractError::UnknownFieldType { .. }
        ));
        assert!(matches!(
            parse_field("e:vector(big)").unwrap_err(),
            ContractError::UnknownFieldType { .. }
        ));
        assert!(matches!(
            parse_field("e:vector").unwrap_err(),
            ContractError::MissingTypeArgument { .. }
        ));
    }

    #[test]
    fn belongs_to_gets_an_index_without_being_asked() {
        let f = parse_field("project:belongs_to(Project)").unwrap();
        assert_eq!(f.ty, FieldType::BelongsTo("Project".into()));
        assert!(f.indexed, "a foreign key without an index is a full scan");
    }

    #[test]
    fn has_many_is_not_a_column() {
        let f = parse_field("items:has_many(Item)").unwrap();
        assert!(!f.ty.is_column());
        assert_eq!(f.ty.sql_type(Dialect::Sqlite), None);
    }

    #[test]
    fn rejects_a_mismatched_strategy() {
        let err = parse_field("name:string@sum").unwrap_err();
        assert!(matches!(err, ContractError::SyncStrategyMismatch { .. }));

        let err = parse_field("volume:u8@crdt").unwrap_err();
        assert!(matches!(err, ContractError::SyncStrategyMismatch { .. }));

        let err = parse_field("name:string@union").unwrap_err();
        assert!(matches!(err, ContractError::SyncStrategyMismatch { .. }));
    }

    #[test]
    fn rejects_malformed_spellings() {
        assert_eq!(parse_field("").unwrap_err(), ContractError::EmptyFieldSpec);
        assert!(matches!(
            parse_field("name").unwrap_err(),
            ContractError::MissingFieldType { .. }
        ));
        assert!(matches!(
            parse_field("Name:string").unwrap_err(),
            ContractError::InvalidFieldName { .. }
        ));
        assert!(matches!(
            parse_field("name:strng").unwrap_err(),
            ContractError::UnknownFieldType { .. }
        ));
        assert!(matches!(
            parse_field("name:string@nope").unwrap_err(),
            ContractError::UnknownSyncStrategy { .. }
        ));
        assert!(matches!(
            parse_field("kind:enum(a,b").unwrap_err(),
            ContractError::UnclosedParen { .. }
        ));
        assert!(matches!(
            parse_field("kind:enum").unwrap_err(),
            ContractError::MissingTypeArgument { .. }
        ));
        assert!(matches!(
            parse_field("name:string(10)").unwrap_err(),
            ContractError::UnexpectedTypeArgument { .. }
        ));
        assert!(matches!(
            parse_field("kind:enum()").unwrap_err(),
            ContractError::EmptyEnum { .. }
        ));
        assert!(matches!(
            parse_field("p:belongs_to(project)").unwrap_err(),
            ContractError::InvalidResourceName { .. }
        ));
    }

    #[test]
    fn parses_a_whole_generator_line() {
        // Exactly the invocation from docs/06-cli.md §2.
        let fields = parse_fields([
            "name:string#",
            "enabled:bool",
            "volume:u8@lww",
            "notes:text@crdt",
        ])
        .unwrap();
        assert_eq!(fields.len(), 4);
        assert!(fields[0].indexed);
        assert_eq!(fields[3].sync, SyncStrategy::CrdtText);
    }
}
