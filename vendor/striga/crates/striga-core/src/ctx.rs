//! The context a command runs in.
//!
//! `Ctx` exists so that the two things a repository must not be allowed to
//! guess — **who** is acting and **which tenant** they are acting in — arrive
//! as data rather than as a parameter the handler may or may not pass.
//!
//! The handler cannot reach around it: the backend methods take `&Ctx` and
//! derive the tenant filter themselves ([`crate::backend::tenant_of`]). There
//! is no argument meaning "all tenants", so "we remembered to add
//! `WHERE workspace_id = ?`" becomes "it is impossible not to add it"
//! (docs/02-decisions.md D3).

use striga_policy::Subject;

/// Who is running the command and where.
#[derive(Debug, Clone)]
pub struct Ctx {
    /// The actor — a human, an agent, a service account. Both go through the
    /// same gate (docs/02-decisions.md D5).
    pub subject: Subject,
    /// The tenant this call is scoped to.
    ///
    /// `None` is legitimate for a single-tenant application. It is **not** a
    /// wildcard: a resource that declares `tenant = workspace` and a context
    /// with no tenant is an error, not a query over everything.
    pub tenant: Option<String>,
    /// A narrowed role the call acts with (`--as <role>`).
    ///
    /// `None` is the normal case: the subject's own verdict decides. `Some`
    /// intersects the subject's verdict with the role's (deny > ask > allow),
    /// so a role can only ever refuse more, never less
    /// (docs/19-phase2-mcp.md §4). Recorded in the audit entry beside the
    /// actor, because "who" without "as what" is half the answer.
    pub role: Option<String>,
}

impl Ctx {
    pub fn new(subject: Subject) -> Self {
        Self {
            subject,
            tenant: None,
            role: None,
        }
    }

    /// The local desktop owner, single-tenant — the `solo` template's context.
    pub fn local() -> Self {
        Self::new(Subject::default())
    }

    pub fn agent(id: impl Into<String>) -> Self {
        Self::new(Subject::agent(id))
    }

    pub fn in_tenant(mut self, tenant: impl Into<String>) -> Self {
        self.tenant = Some(tenant.into());
        self
    }

    /// Acts with a narrowed role: the gate intersects the subject's verdict
    /// with the role's (deny > ask > allow).
    pub fn as_role(mut self, role: impl Into<String>) -> Self {
        self.role = Some(role.into());
        self
    }

    /// The actor as it appears in the audit entry.
    pub fn actor(&self) -> String {
        self.subject.audit_id()
    }
}

impl Default for Ctx {
    fn default() -> Self {
        Self::local()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_context_is_the_local_owner_and_single_tenant() {
        let ctx = Ctx::default();
        assert_eq!(ctx.actor(), "human:local");
        assert!(ctx.tenant.is_none());
    }

    #[test]
    fn an_agent_context_is_distinguishable_in_the_audit_trail() {
        let ctx = Ctx::agent("claude").in_tenant("ws-1");
        assert_eq!(ctx.actor(), "agent:claude");
        assert_eq!(ctx.tenant.as_deref(), Some("ws-1"));
    }

    #[test]
    fn a_role_narrows_the_context_without_changing_the_actor() {
        let ctx = Ctx::agent("claude").as_role("viewer");
        assert_eq!(ctx.actor(), "agent:claude");
        assert_eq!(ctx.role.as_deref(), Some("viewer"));
    }
}
