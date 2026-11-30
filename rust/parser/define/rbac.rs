/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use crate::{
    common::{Spanned, error::TypeQLError},
    parser::{
        IntoChildNodes, Node, Rule, RuleMatcher,
        type_::{visit_label, visit_label_scoped},
        visit_identifier,
    },
    schema::definable::rbac::{RBAC, RBACAccess, RBACAccessTarget},
};

pub(in crate::parser) fn visit_definition_rbac(node: Node<'_>) -> RBAC {
    debug_assert_eq!(node.as_rule(), Rule::definition_rbac);
    let span = node.span();
    let mut children = node.into_children();
    let kind = children.try_consume_expected(Rule::RBAC).map(|_| ());
    let identifier = visit_identifier(children.consume_expected(Rule::identifier));
    let type_access = children.map(visit_rbac_access).collect();
    RBAC::new(span, kind, identifier, type_access)
}

pub(in crate::parser) fn visit_rbac_access(node: Node<'_>) -> RBACAccess {
    debug_assert_eq!(node.as_rule(), Rule::rbac_access);
    let mut children = node.into_children();
    let keyword = children.consume_any();
    let targets = children.map(visit_rbac_access_target).collect();
    match keyword.as_rule() {
        Rule::READS => RBACAccess::Read(targets),
        Rule::WRITES => RBACAccess::Write(targets),
        _ => unreachable!("{}", TypeQLError::IllegalGrammar { input: keyword.as_str().to_owned() }),
    }
}

fn visit_rbac_access_target(node: Node<'_>) -> RBACAccessTarget {
    debug_assert_eq!(node.as_rule(), Rule::rbac_access_target);
    let span = node.span();
    let child = node.into_child();
    match child.as_rule() {
        Rule::label => RBACAccessTarget::Label { label: visit_label(child), span },
        Rule::label_scoped => RBACAccessTarget::ScopedLabel { label: visit_label_scoped(child), span },
        _ => unreachable!("{}", TypeQLError::IllegalGrammar { input: child.as_str().to_owned() }),
    }
}
