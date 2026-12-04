//! Pure ACL evaluation.
//!
//! Rules (ADR-0020):
//! 1. Default deny: no covering grant means deny.
//! 2. Deny wins: a covering deny beats any allow, whatever the depth of either.
//! 3. Effective right = intersection of every layer present. A layer this build cannot evaluate
//!    (anything but [`AclLayer::Principal`]) and an empty layer list both deny.
//! 4. A grant on a scope covers everything under it (vault, then project, then thread), never above
//!    it and never another vault.
//!
//! Nothing here reads storage or caches: the caller passes the grants it just read.

use emza_application::vault::{
    AclLayer, Action, Decision, DecisionReason, Effect, Grant, LayerGrants, ScopeFilter, VaultScope,
};
use emza_domain::ids::PrincipalId;

fn deny(reason: DecisionReason) -> Decision {
    Decision {
        effect: Effect::Deny,
        reason,
    }
}

/// Decides whether `principal` may do `action` on exactly `target` (a document's scope, or the
/// scope a create, grant or whole-scope request names).
pub fn evaluate(
    principal: &PrincipalId,
    action: Action,
    target: &VaultScope,
    layers: &[LayerGrants],
) -> Decision {
    if layers.is_empty() {
        return deny(DecisionReason::UnknownLayer);
    }
    // Check every layer is known before looking at any grant, so an unknown layer can never be
    // masked by an earlier explicit result.
    if layers.iter().any(|l| l.layer != AclLayer::Principal) {
        return deny(DecisionReason::UnknownLayer);
    }
    for layer in layers {
        let mut allowed = false;
        for g in &layer.grants {
            if &g.principal != principal || g.action != action || !g.scope.covers(target) {
                continue;
            }
            match g.effect {
                Effect::Deny => return deny(DecisionReason::ExplicitDeny),
                Effect::Allow => allowed = true,
            }
        }
        if !allowed {
            return deny(DecisionReason::DefaultDeny);
        }
    }
    Decision {
        effect: Effect::Allow,
        reason: DecisionReason::Allowed,
    }
}

/// True when adding (`revoking == false`) or removing (`revoking == true`) a grant of `effect`
/// **widens** what someone may do: adding an `Allow`, or removing a `Deny`. Adding a `Deny` and
/// removing an `Allow` only narrow. Widening needs the `Grant` right **and** the right being
/// handed out, so nobody can give a right they do not hold (ADR-0020 b.8).
pub fn widens_access(effect: Effect, revoking: bool) -> bool {
    matches!(
        (effect, revoking),
        (Effect::Allow, false) | (Effect::Deny, true)
    )
}

/// For a list or search over `requested` (and everything under it): the part the principal may
/// touch, or the denying [`Decision`]. A deny that covers `requested` refuses the whole request; a
/// deny narrower than `requested` becomes an exclusion; an allow narrower than `requested` limits the
/// result to itself.
///
/// Only one [`AclLayer::Principal`] layer is accepted; any other layer shape denies (fail closed),
/// because intersecting filters of several layers is not defined until a second layer exists.
pub fn scope_filter(
    principal: &PrincipalId,
    action: Action,
    requested: &VaultScope,
    layers: &[LayerGrants],
) -> Result<ScopeFilter, Decision> {
    let [layer] = layers else {
        return Err(deny(DecisionReason::UnknownLayer));
    };
    if layer.layer != AclLayer::Principal {
        return Err(deny(DecisionReason::UnknownLayer));
    }
    let mut include: Vec<VaultScope> = Vec::new();
    let mut exclude: Vec<VaultScope> = Vec::new();
    for g in relevant(&layer.grants, principal, action, requested) {
        match g.effect {
            Effect::Deny if g.scope.covers(requested) => {
                return Err(deny(DecisionReason::ExplicitDeny));
            }
            Effect::Deny => exclude.push(g.scope.clone()),
            Effect::Allow if g.scope.covers(requested) => include.push(requested.clone()),
            Effect::Allow => include.push(g.scope.clone()),
        }
    }
    ScopeFilter::new(requested.vault().clone(), include, exclude)
        .ok_or_else(|| deny(DecisionReason::DefaultDeny))
}

/// Grants of `principal` for `action` whose scope is on the same branch as `requested` (wider than,
/// equal to, or narrower than it).
fn relevant<'a>(
    grants: &'a [Grant],
    principal: &'a PrincipalId,
    action: Action,
    requested: &'a VaultScope,
) -> impl Iterator<Item = &'a Grant> + 'a {
    grants.iter().filter(move |g| {
        &g.principal == principal
            && g.action == action
            && (g.scope.covers(requested) || requested.covers(&g.scope))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use emza_domain::ids::{ProjectId, ThreadId, VaultId};

    fn pid(s: &str) -> PrincipalId {
        PrincipalId::parse(s).expect("valid id")
    }
    fn vault(s: &str) -> VaultScope {
        VaultScope::vault_wide(VaultId::parse(s).expect("valid id"))
    }
    fn project(v: &str, p: &str) -> VaultScope {
        VaultScope::project(
            VaultId::parse(v).expect("valid id"),
            ProjectId::parse(p).expect("valid id"),
        )
    }
    fn thread(v: &str, p: &str, t: &str) -> VaultScope {
        VaultScope::new(
            VaultId::parse(v).expect("valid id"),
            Some(ProjectId::parse(p).expect("valid id")),
            Some(ThreadId::parse(t).expect("valid id")),
        )
        .expect("scope")
    }
    fn grant(who: &str, scope: VaultScope, action: Action, effect: Effect) -> Grant {
        Grant {
            principal: pid(who),
            scope,
            action,
            effect,
        }
    }
    fn layer(grants: Vec<Grant>) -> Vec<LayerGrants> {
        vec![LayerGrants {
            layer: AclLayer::Principal,
            grants,
        }]
    }

    #[test]
    fn default_deny_without_grant() {
        let d = evaluate(&pid("u"), Action::Read, &vault("a"), &layer(vec![]));
        assert_eq!(d.effect, Effect::Deny);
        assert_eq!(d.reason, DecisionReason::DefaultDeny);
    }

    #[test]
    fn deny_beats_allow_at_any_depth() {
        let g = vec![
            grant("u", vault("a"), Action::Read, Effect::Allow),
            grant("u", project("a", "p"), Action::Read, Effect::Deny),
        ];
        let l = layer(g);
        assert!(evaluate(&pid("u"), Action::Read, &vault("a"), &l).is_allowed());
        let d = evaluate(&pid("u"), Action::Read, &thread("a", "p", "t"), &l);
        assert_eq!(d.reason, DecisionReason::ExplicitDeny);
    }

    #[test]
    fn unknown_layer_fails_closed() {
        let allow = grant("u", vault("a"), Action::Read, Effect::Allow);
        let mut l = layer(vec![allow.clone()]);
        l.push(LayerGrants {
            layer: AclLayer::Bot,
            grants: vec![allow],
        });
        let d = evaluate(&pid("u"), Action::Read, &vault("a"), &l);
        assert_eq!(d.reason, DecisionReason::UnknownLayer);
        assert!(!evaluate(&pid("u"), Action::Read, &vault("a"), &[]).is_allowed());
    }

    #[test]
    fn other_principal_other_action_other_vault_do_not_count() {
        let l = layer(vec![grant("u", vault("a"), Action::Read, Effect::Allow)]);
        assert!(!evaluate(&pid("w"), Action::Read, &vault("a"), &l).is_allowed());
        assert!(!evaluate(&pid("u"), Action::Update, &vault("a"), &l).is_allowed());
        assert!(!evaluate(&pid("u"), Action::Read, &vault("b"), &l).is_allowed());
    }

    #[test]
    fn filter_excludes_a_denied_branch_and_refuses_a_denied_request() {
        let l = layer(vec![
            grant("u", vault("a"), Action::Search, Effect::Allow),
            grant("u", project("a", "p"), Action::Search, Effect::Deny),
        ]);
        let f = scope_filter(&pid("u"), Action::Search, &vault("a"), &l).expect("filter");
        assert!(f.admits(&project("a", "q")));
        assert!(!f.admits(&thread("a", "p", "t")));
        let denied = scope_filter(&pid("u"), Action::Search, &thread("a", "p", "t"), &l);
        assert_eq!(
            denied.expect_err("denied").reason,
            DecisionReason::ExplicitDeny
        );
    }

    #[test]
    fn only_adding_allow_or_removing_deny_widens() {
        assert!(widens_access(Effect::Allow, false));
        assert!(widens_access(Effect::Deny, true));
        assert!(!widens_access(Effect::Deny, false));
        assert!(!widens_access(Effect::Allow, true));
        // A holder of `grant` alone fails the second check, so it cannot hand itself `read`.
        let l = layer(vec![grant("u", vault("a"), Action::Grant, Effect::Allow)]);
        assert!(evaluate(&pid("u"), Action::Grant, &vault("a"), &l).is_allowed());
        assert!(!evaluate(&pid("u"), Action::Read, &vault("a"), &l).is_allowed());
    }

    #[test]
    fn filter_narrows_to_a_narrower_allow() {
        let l = layer(vec![grant(
            "u",
            project("a", "p"),
            Action::List,
            Effect::Allow,
        )]);
        let f = scope_filter(&pid("u"), Action::List, &vault("a"), &l).expect("filter");
        assert!(f.admits(&project("a", "p")));
        assert!(!f.admits(&project("a", "q")));
        assert!(!f.admits(&vault("a")));
    }
}
