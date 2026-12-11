//! The JSON file log — one [`Backend`] among others.
//!
//! This was the whole of Phase 0's runtime (docs/14-phase0-runtime.md). It
//! stays, for the two configurations that genuinely want it: `store = "none"`
//! and `store = "file-log"` (docs/12-data.md §3). What changed in Phase 1 is
//! that it is no longer the *only* path — `striga-data` opens SQLite when the
//! manifest asks for a relational store, and [`FileLog::report`] names which
//! of the two is actually open.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use striga_contract::meta::ResourceMeta;
use uuid::Uuid;

use crate::backend::{Backend, BoxFuture, require_fields, tenant_column, tenant_of};
use crate::ctx::Ctx;
use crate::error::{Error, Result};

/// What this backend persists. Not a SQL dialect.
pub const BACKEND_ID: &str = "file-log";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct LogFile {
    /// `resource name → records`. A `BTreeMap` so the file is stable in a git
    /// diff — a log whose key order changes per run is a log nobody reviews.
    resources: BTreeMap<String, Vec<Value>>,
}

/// An append-mostly JSON document, read whole and written atomically.
#[derive(Debug)]
pub struct FileLog {
    /// The store id from `striga.toml`, e.g. `sqlite`. Reported, never opened.
    manifest_store: String,
    path: PathBuf,
    rows: Mutex<LogFile>,
}

impl FileLog {
    /// Opens or creates the log.
    ///
    /// `manifest_store` is carried so [`FileLog::report`] can name both the
    /// store the project asked for and the one in use. When those differ the
    /// difference is the single most important thing the process can say about
    /// itself.
    pub fn open(path: impl Into<PathBuf>, manifest_store: impl Into<String>) -> Result<Self> {
        let path = path.into();
        let rows = if path.exists() {
            let raw = fs::read_to_string(&path).map_err(|source| Error::Read {
                path: path.clone(),
                source,
            })?;
            serde_json::from_str(&raw).map_err(|source| Error::Parse {
                path: path.clone(),
                source,
            })?
        } else {
            LogFile::default()
        };

        Ok(Self {
            manifest_store: manifest_store.into(),
            path,
            rows: Mutex::new(rows),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Whether the manifest asked for a store this backend is not.
    pub fn substitutes_manifest_store(&self) -> bool {
        self.manifest_store != BACKEND_ID && self.manifest_store != "none"
    }

    fn persist(&self, guard: &LogFile) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(guard).expect("the log file is json-shaped");
        write_atomic(&self.path, &bytes)
    }

    /// Runs `op` against the records of one resource, under the lock.
    fn with_table<T>(
        &self,
        resource: &ResourceMeta,
        tenant: Option<&str>,
        mutating: bool,
        op: impl FnOnce(&mut Vec<Value>) -> Result<T>,
    ) -> Result<T> {
        let mut guard = self
            .rows
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let table = guard
            .resources
            .entry(resource.name.to_string())
            .or_default();

        let outcome = op(table);

        // The tenant column is written into the record by `create`, so there
        // is nothing extra to persist here; the filter happens on read.
        let _ = tenant;

        if mutating && outcome.is_ok() {
            self.persist(&guard)?;
        }
        outcome
    }
}

/// Whether a record belongs to the tenant the call is scoped to.
///
/// A record with no tenant column is visible to a call with no tenant, and to
/// nothing else: the alternative — treating a missing column as "belongs to
/// everyone" — would leak rows written before the resource became
/// multi-tenant.
fn in_tenant(record: &Value, column: Option<&str>, tenant: Option<&str>) -> bool {
    match (column, tenant) {
        (None, _) => true,
        (Some(column), Some(tenant)) => record.get(column).and_then(Value::as_str) == Some(tenant),
        (Some(_), None) => false,
    }
}

fn find_index(
    table: &[Value],
    resource: &ResourceMeta,
    id: &str,
    column: Option<&str>,
    tenant: Option<&str>,
) -> Result<usize> {
    table
        .iter()
        .position(|row| {
            row.get("id").and_then(Value::as_str) == Some(id) && in_tenant(row, column, tenant)
        })
        .ok_or_else(|| Error::NotFound {
            resource: resource.name.to_string(),
            id: id.to_string(),
        })
}

impl Backend for FileLog {
    fn id(&self) -> &str {
        BACKEND_ID
    }

    fn report(&self) -> String {
        if self.substitutes_manifest_store() {
            format!(
                "data: manifest store `{manifest}` is not opened; the runtime is `{BACKEND_ID}` at `{path}`",
                manifest = self.manifest_store,
                path = self.path.display(),
            )
        } else {
            format!(
                "data: store `{BACKEND_ID}` at `{path}`",
                path = self.path.display()
            )
        }
    }

    fn list<'a>(
        &'a self,
        ctx: &'a Ctx,
        resource: &'a ResourceMeta,
    ) -> BoxFuture<'a, Result<Value>> {
        Box::pin(async move {
            let tenant = tenant_of(ctx, resource)?;
            let column = tenant_column(resource);
            self.with_table(resource, tenant.as_deref(), false, |table| {
                Ok(Value::Array(
                    table
                        .iter()
                        .filter(|row| in_tenant(row, column.as_deref(), tenant.as_deref()))
                        .cloned()
                        .collect(),
                ))
            })
        })
    }

    fn get<'a>(
        &'a self,
        ctx: &'a Ctx,
        resource: &'a ResourceMeta,
        id: &'a str,
    ) -> BoxFuture<'a, Result<Value>> {
        Box::pin(async move {
            let tenant = tenant_of(ctx, resource)?;
            let column = tenant_column(resource);
            self.with_table(resource, tenant.as_deref(), false, |table| {
                let at = find_index(table, resource, id, column.as_deref(), tenant.as_deref())?;
                Ok(table[at].clone())
            })
        })
    }

    fn create<'a>(
        &'a self,
        ctx: &'a Ctx,
        resource: &'a ResourceMeta,
        args: &'a Map<String, Value>,
    ) -> BoxFuture<'a, Result<Value>> {
        Box::pin(async move {
            let tenant = tenant_of(ctx, resource)?;
            require_fields(resource, args)?;

            let mut record = Map::new();
            record.insert("id".into(), Value::String(Uuid::new_v4().to_string()));
            for field in resource.fields {
                if field.is_id {
                    continue;
                }
                if let Some(value) = args.get(field.name) {
                    record.insert(field.name.to_string(), value.clone());
                }
            }
            if let (Some(column), Some(tenant)) = (tenant_column(resource), tenant.as_deref()) {
                record.insert(column, Value::String(tenant.to_string()));
            }
            let now = Utc::now().to_rfc3339();
            record.insert("created_at".into(), Value::String(now.clone()));
            record.insert("updated_at".into(), Value::String(now));

            let value = Value::Object(record);
            self.with_table(resource, tenant.as_deref(), true, |table| {
                table.push(value.clone());
                Ok(value)
            })
        })
    }

    fn update<'a>(
        &'a self,
        ctx: &'a Ctx,
        resource: &'a ResourceMeta,
        id: &'a str,
        args: &'a Map<String, Value>,
    ) -> BoxFuture<'a, Result<Value>> {
        Box::pin(async move {
            let tenant = tenant_of(ctx, resource)?;
            let column = tenant_column(resource);
            self.with_table(resource, tenant.as_deref(), true, |table| {
                let at = find_index(table, resource, id, column.as_deref(), tenant.as_deref())?;
                let Value::Object(record) = &mut table[at] else {
                    return Err(Error::NotFound {
                        resource: resource.name.to_string(),
                        id: id.to_string(),
                    });
                };
                // Only declared fields are written, and never `id` or the
                // tenant: an update is a patch of the record's own data, not a
                // way to move it to another tenant.
                for (key, value) in args {
                    if key == "id" || Some(key.as_str()) == column.as_deref() {
                        continue;
                    }
                    if resource.field(key).is_some_and(|field| !field.is_id) {
                        record.insert(key.clone(), value.clone());
                    }
                }
                record.insert("updated_at".into(), Value::String(Utc::now().to_rfc3339()));
                Ok(Value::Object(record.clone()))
            })
        })
    }

    fn delete<'a>(
        &'a self,
        ctx: &'a Ctx,
        resource: &'a ResourceMeta,
        id: &'a str,
    ) -> BoxFuture<'a, Result<Value>> {
        Box::pin(async move {
            let tenant = tenant_of(ctx, resource)?;
            let column = tenant_column(resource);
            self.with_table(resource, tenant.as_deref(), true, |table| {
                let at = find_index(table, resource, id, column.as_deref(), tenant.as_deref())?;
                table.remove(at);
                Ok(Value::Null)
            })
        })
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| Error::Write {
            path: path.to_path_buf(),
            source,
        })?;
    }
    let tmp = path.with_extension("json.tmp");
    {
        let mut file = fs::File::create(&tmp).map_err(|source| Error::Write {
            path: path.to_path_buf(),
            source,
        })?;
        file.write_all(bytes).map_err(|source| Error::Write {
            path: path.to_path_buf(),
            source,
        })?;
    }
    fs::rename(&tmp, path).map_err(|source| Error::Write {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing;

    #[test]
    fn the_report_names_both_stores_when_they_differ() {
        let dir = testing::tempdir("file-log-report");
        let log = FileLog::open(dir.join("phase0.json"), "sqlite").unwrap();
        let report = log.report();
        assert!(report.contains("sqlite"), "{report}");
        assert!(report.contains("is not opened"), "{report}");
        assert!(report.contains(BACKEND_ID), "{report}");

        let honest = FileLog::open(dir.join("phase0.json"), "file-log").unwrap();
        assert!(
            !honest.report().contains("is not opened"),
            "{}",
            honest.report()
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_record_survives_a_reopen() {
        let dir = testing::tempdir("file-log-reopen");
        let path = dir.join("phase0.json");
        let ctx = Ctx::local();

        let created = testing::block_on(async {
            let log = FileLog::open(&path, "file-log").unwrap();
            log.create(&ctx, &testing::NOTE, &testing::args(&[("title", "hello")]))
                .await
                .unwrap()
        });
        assert_eq!(created["title"], "hello");

        let listed = testing::block_on(async {
            let log = FileLog::open(&path, "file-log").unwrap();
            log.list(&ctx, &testing::NOTE).await.unwrap()
        });
        assert_eq!(listed.as_array().unwrap().len(), 1);
        assert_eq!(listed[0]["title"], "hello");

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The tenant guard, end to end on the log: one tenant does not see the
    /// other's rows, and a call with no tenant sees neither.
    #[test]
    fn rows_are_invisible_outside_their_tenant() {
        let dir = testing::tempdir("file-log-tenant");
        let log = FileLog::open(dir.join("phase0.json"), "file-log").unwrap();

        testing::block_on(async {
            for (tenant, title) in [("ws-1", "first"), ("ws-2", "second")] {
                log.create(
                    &Ctx::local().in_tenant(tenant),
                    &testing::SCOPED_NOTE,
                    &testing::args(&[("title", title)]),
                )
                .await
                .unwrap();
            }

            let first = log
                .list(&Ctx::local().in_tenant("ws-1"), &testing::SCOPED_NOTE)
                .await
                .unwrap();
            assert_eq!(first.as_array().unwrap().len(), 1);
            assert_eq!(first[0]["title"], "first");
            assert_eq!(first[0]["workspace_id"], "ws-1");

            // A context with no tenant is an error, not a view of everything.
            let err = log
                .list(&Ctx::local(), &testing::SCOPED_NOTE)
                .await
                .unwrap_err();
            assert!(matches!(err, Error::TenantRequired { .. }));
        });

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn one_tenant_cannot_read_or_delete_anothers_record() {
        let dir = testing::tempdir("file-log-cross");
        let log = FileLog::open(dir.join("phase0.json"), "file-log").unwrap();

        testing::block_on(async {
            let mine = log
                .create(
                    &Ctx::local().in_tenant("ws-1"),
                    &testing::SCOPED_NOTE,
                    &testing::args(&[("title", "mine")]),
                )
                .await
                .unwrap();
            let id = mine["id"].as_str().unwrap();

            let other = Ctx::local().in_tenant("ws-2");
            assert!(matches!(
                log.get(&other, &testing::SCOPED_NOTE, id)
                    .await
                    .unwrap_err(),
                Error::NotFound { .. }
            ));
            assert!(matches!(
                log.delete(&other, &testing::SCOPED_NOTE, id)
                    .await
                    .unwrap_err(),
                Error::NotFound { .. }
            ));
            // The owner still can.
            log.get(&Ctx::local().in_tenant("ws-1"), &testing::SCOPED_NOTE, id)
                .await
                .unwrap();
        });

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_update_is_a_patch_and_cannot_move_the_record() {
        let dir = testing::tempdir("file-log-patch");
        let log = FileLog::open(dir.join("phase0.json"), "file-log").unwrap();
        let ctx = Ctx::local().in_tenant("ws-1");

        testing::block_on(async {
            let created = log
                .create(
                    &ctx,
                    &testing::SCOPED_NOTE,
                    &testing::args(&[("title", "before"), ("body", "kept")]),
                )
                .await
                .unwrap();
            let id = created["id"].as_str().unwrap().to_string();

            let patched = log
                .update(
                    &ctx,
                    &testing::SCOPED_NOTE,
                    &id,
                    &testing::args(&[
                        ("title", "after"),
                        ("id", "forged"),
                        ("workspace_id", "ws-2"),
                    ]),
                )
                .await
                .unwrap();

            assert_eq!(patched["title"], "after");
            assert_eq!(patched["body"], "kept", "an absent key means `unchanged`");
            assert_eq!(patched["id"], id.as_str(), "`id` is not patchable");
            assert_eq!(
                patched["workspace_id"], "ws-1",
                "an update cannot move a record to another tenant"
            );
        });

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_required_field_is_refused() {
        let dir = testing::tempdir("file-log-required");
        let log = FileLog::open(dir.join("phase0.json"), "file-log").unwrap();
        testing::block_on(async {
            let err = log
                .create(&Ctx::local(), &testing::NOTE, &Map::new())
                .await
                .unwrap_err();
            assert!(matches!(err, Error::MissingArg(ref f) if f == "title"));
        });
        let _ = std::fs::remove_dir_all(&dir);
    }
}
