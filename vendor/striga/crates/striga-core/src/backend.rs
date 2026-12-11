//! The repository boundary.
//!
//! One trait with five operations, because the contract derives exactly five
//! commands per resource (`Action::ALL`). A backend implements storage; it
//! does not implement *policy*, *audit* or *events* — those happen in
//! [`crate::app::App`] before and after the call, so there is no way to reach
//! storage without passing them (docs/03-architecture.md §4).
//!
//! The futures are boxed by hand rather than through `async-trait`:
//! `async fn` in a trait is not `dyn`-compatible, the backend is chosen at
//! runtime from the manifest, and a macro crate for four signatures is a
//! dependency the version matrix does not need.
//!
//! The tenant guard lives here, in [`tenant_of`], and not in each backend:
//! a guard reimplemented per backend is a guard that is wrong in one of them.

use std::fmt;
use std::future::Future;
use std::pin::Pin;

use serde_json::{Map, Value};
use striga_contract::meta::ResourceMeta;

use crate::ctx::Ctx;
use crate::error::{Error, Result};

/// A boxed future, so [`Backend`] stays usable behind `dyn`.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Where records actually live.
pub trait Backend: Send + Sync + fmt::Debug {
    /// The backend's id: `sqlite`, `file-log`. Appears at startup and in
    /// `striga doctor`.
    fn id(&self) -> &str;

    /// One line naming the store the manifest asked for **and** the one that
    /// is open.
    ///
    /// The two can differ and the difference must never be silent: Phase 0
    /// shipped a manifest saying `sqlite` over a JSON file log, and the only
    /// thing that made that honest was this line
    /// (docs/03-architecture.md §5, docs/14-phase0-runtime.md).
    fn report(&self) -> String;

    /// Whether this backend persists to something a `db:*` command can touch.
    fn is_relational(&self) -> bool {
        false
    }

    fn list<'a>(&'a self, ctx: &'a Ctx, resource: &'a ResourceMeta)
    -> BoxFuture<'a, Result<Value>>;

    fn get<'a>(
        &'a self,
        ctx: &'a Ctx,
        resource: &'a ResourceMeta,
        id: &'a str,
    ) -> BoxFuture<'a, Result<Value>>;

    fn create<'a>(
        &'a self,
        ctx: &'a Ctx,
        resource: &'a ResourceMeta,
        args: &'a Map<String, Value>,
    ) -> BoxFuture<'a, Result<Value>>;

    fn update<'a>(
        &'a self,
        ctx: &'a Ctx,
        resource: &'a ResourceMeta,
        id: &'a str,
        args: &'a Map<String, Value>,
    ) -> BoxFuture<'a, Result<Value>>;

    fn delete<'a>(
        &'a self,
        ctx: &'a Ctx,
        resource: &'a ResourceMeta,
        id: &'a str,
    ) -> BoxFuture<'a, Result<Value>>;
}

/// The tenant value a query must filter on.
///
/// Three cases, and the third is the whole point:
///
/// - the resource is not multi-tenant → `None`, no filter;
/// - the resource is multi-tenant and the context has a tenant → filter on it;
/// - the resource is multi-tenant and the context has none → **error**.
///
/// The third case is deliberately not "no filter". A handler that forgot the
/// tenant would otherwise read every tenant's rows, which is the failure this
/// layer exists to make impossible rather than merely discouraged
/// (docs/02-decisions.md D3).
pub fn tenant_of(ctx: &Ctx, resource: &ResourceMeta) -> Result<Option<String>> {
    match (resource.tenant, ctx.tenant.as_deref()) {
        (None, _) => Ok(None),
        (Some(_), Some(tenant)) => Ok(Some(tenant.to_string())),
        (Some(tenant), None) => Err(Error::TenantRequired {
            resource: resource.name.to_string(),
            tenant: tenant.to_string(),
        }),
    }
}

/// The tenant **column** a multi-tenant resource filters on.
///
/// `workspace` in the contract is `workspace_id` in the table — the same rule
/// as [`striga_contract::Resource::tenant_column`], which is what the
/// migration generator used, so the two cannot disagree.
pub fn tenant_column(resource: &ResourceMeta) -> Option<String> {
    resource.tenant.map(|tenant| format!("{tenant}_id"))
}

/// Checks that every non-optional field has a value in `args`.
///
/// Shared by the backends so "which fields are required" is answered once,
/// from the registry, rather than once per storage engine.
pub fn require_fields(resource: &ResourceMeta, args: &Map<String, Value>) -> Result<()> {
    for field in resource.fields {
        if field.is_id || field.optional {
            continue;
        }
        if !args.contains_key(field.name) {
            return Err(Error::MissingArg(field.name.to_string()));
        }
    }
    Ok(())
}

/// A required string argument, e.g. `id`.
pub fn require_string(args: &Map<String, Value>, name: &str) -> Result<String> {
    match args.get(name) {
        Some(Value::String(value)) if !value.is_empty() => Ok(value.clone()),
        _ => Err(Error::MissingArg(name.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use striga_contract::field::SyncStrategy;
    use striga_contract::meta::FieldMeta;

    static FIELDS: &[FieldMeta] = &[
        FieldMeta {
            name: "id",
            ty: "id(Note)",
            optional: false,
            indexed: false,
            sensitive: false,
            is_id: true,
            sync: SyncStrategy::Lww,
            max: None,
        },
        FieldMeta {
            name: "title",
            ty: "string",
            optional: false,
            indexed: true,
            sensitive: false,
            is_id: false,
            sync: SyncStrategy::Lww,
            max: None,
        },
        FieldMeta {
            name: "body",
            ty: "text",
            optional: true,
            indexed: false,
            sensitive: false,
            is_id: false,
            sync: SyncStrategy::Lww,
            max: None,
        },
    ];

    static SINGLE: ResourceMeta = ResourceMeta {
        name: "Note",
        table: "notes",
        tenant: None,
        fields: FIELDS,
    };

    static SCOPED: ResourceMeta = ResourceMeta {
        name: "Note",
        table: "notes",
        tenant: Some("workspace"),
        fields: FIELDS,
    };

    #[test]
    fn a_single_tenant_resource_needs_no_filter() {
        assert_eq!(tenant_of(&Ctx::local(), &SINGLE).unwrap(), None);
        assert_eq!(tenant_column(&SINGLE), None);
    }

    #[test]
    fn a_scoped_resource_filters_on_the_contexts_tenant() {
        let ctx = Ctx::local().in_tenant("ws-1");
        assert_eq!(tenant_of(&ctx, &SCOPED).unwrap(), Some("ws-1".to_string()));
        assert_eq!(tenant_column(&SCOPED).as_deref(), Some("workspace_id"));
    }

    /// The guard: a missing tenant is an error, never "every tenant".
    #[test]
    fn a_scoped_resource_without_a_tenant_is_an_error_not_a_wildcard() {
        let err = tenant_of(&Ctx::local(), &SCOPED).unwrap_err();
        assert!(matches!(err, Error::TenantRequired { .. }));
        let text = err.to_string();
        assert!(text.contains("Note"), "{text}");
        assert!(text.contains("workspace"), "{text}");
    }

    #[test]
    fn required_fields_come_from_the_registry() {
        let mut args = Map::new();
        let err = require_fields(&SINGLE, &args).unwrap_err();
        assert!(matches!(err, Error::MissingArg(ref f) if f == "title"));

        args.insert("title".into(), Value::String("x".into()));
        // `body` is optional and `id` is assigned by the backend.
        require_fields(&SINGLE, &args).unwrap();
    }

    #[test]
    fn an_empty_string_is_not_an_identifier() {
        let mut args = Map::new();
        args.insert("id".into(), Value::String(String::new()));
        assert!(require_string(&args, "id").is_err());
        args.insert("id".into(), Value::String("n1".into()));
        assert_eq!(require_string(&args, "id").unwrap(), "n1");
    }
}
