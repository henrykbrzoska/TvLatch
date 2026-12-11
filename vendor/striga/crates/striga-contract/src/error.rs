//! Contract model errors.

use thiserror::Error;

/// A contract parsing or validation error.
///
/// Every variant is written for a human, because it lands straight on
/// `striga`'s stderr — a generator that fails without naming the field costs
/// more than a generator that does not exist.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ContractError {
    #[error("empty field spec")]
    EmptyFieldSpec,

    #[error("field spec `{spec}` has no `:` separator (expected `name:type`)")]
    MissingFieldType { spec: String },

    #[error("field name `{name}` is not a valid snake_case identifier")]
    InvalidFieldName { name: String },

    #[error("unknown field type `{ty}` in `{spec}`")]
    UnknownFieldType { spec: String, ty: String },

    #[error("unknown sync strategy `@{strategy}` in `{spec}`")]
    UnknownSyncStrategy { spec: String, strategy: String },

    #[error("unclosed parenthesis in `{spec}`")]
    UnclosedParen { spec: String },

    #[error("type `{ty}` in `{spec}` requires a parenthesised argument")]
    MissingTypeArgument { spec: String, ty: String },

    #[error("type `{ty}` in `{spec}` takes no parenthesised argument")]
    UnexpectedTypeArgument { spec: String, ty: String },

    #[error("the enum in `{spec}` has no variants")]
    EmptyEnum { spec: String },

    #[error("enum variant `{variant}` in `{spec}` is not a valid identifier")]
    InvalidEnumVariant { spec: String, variant: String },

    #[error("resource name `{name}` is not a valid PascalCase identifier")]
    InvalidResourceName { name: String },

    #[error("strategy `@{strategy}` does not apply to type `{ty}` of field `{field}`: {reason}")]
    SyncStrategyMismatch {
        field: String,
        ty: String,
        strategy: String,
        reason: &'static str,
    },

    #[error("resource `{resource}` has a duplicate field `{field}`")]
    DuplicateField { resource: String, field: String },

    #[error("resource `{resource}` has no field marked `#[striga(id)]`")]
    MissingId { resource: String },

    #[error("resource `{resource}` has more than one id field: `{first}` and `{second}`")]
    DuplicateId {
        resource: String,
        first: String,
        second: String,
    },

    #[error("the contract has a duplicate resource `{name}`")]
    DuplicateResource { name: String },

    #[error("the contract has a duplicate command `{name}`")]
    DuplicateCommand { name: String },

    #[error("the contract has a duplicate event `{name}`")]
    DuplicateEvent { name: String },

    #[error("field `{resource}.{field}` points at an unknown resource `{target}`")]
    UnknownRelationTarget {
        resource: String,
        field: String,
        target: String,
    },

    #[error("command `{command}` emits an unknown event `{event}`")]
    UnknownCommandEvent { command: String, event: String },

    #[error("command name `{name}` is not a valid snake_case identifier")]
    InvalidCommandName { name: String },
}

pub type Result<T> = std::result::Result<T, ContractError>;
