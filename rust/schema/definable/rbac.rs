/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use std::fmt;

use crate::{
    Identifier, ScopedLabel,
    common::{Span, Spanned, token},
    pretty::{Pretty, indent},
    type_::Label,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RBAC {
    pub span: Option<Span>,
    pub kind: Option<()>,
    pub identifier: Identifier,
    pub type_access: Vec<RBACAccess>,
}

impl RBAC {
    pub fn new(span: Option<Span>, kind: Option<()>, identifier: Identifier, type_access: Vec<RBACAccess>) -> Self {
        Self { span, kind, identifier, type_access }
    }
}

impl Spanned for RBAC {
    fn span(&self) -> Option<Span> {
        self.span
    }
}

impl Pretty for RBAC {
    fn fmt(&self, indent_level: usize, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", token::Keyword::Rbac, self.identifier)?;
        for access in &self.type_access {
            write!(f, ",")?;
            writeln!(f)?;
            indent(indent_level, f)?;
            write!(f, "{}", access)?;
        }
        f.write_str(";")
    }
}

impl fmt::Display for RBAC {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", token::Keyword::Rbac, self.identifier)?;
        for access in &self.type_access {
            write!(f, ", {}", access)?;
        }
        f.write_str(";")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RBACAccess {
    Read(Vec<RBACAccessTarget>),
    Write(Vec<RBACAccessTarget>),
}

impl fmt::Display for RBACAccess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (access, targets) = match self {
            Self::Read(labels) => (token::Keyword::Reads, labels),
            Self::Write(labels) => (token::Keyword::Writes, labels),
        };

        write!(f, "{} {{ {}", access, targets[0])?;
        for target in &targets[1..] {
            write!(f, ", {}", target)?;
        }
        write!(f, " }}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RBACAccessTarget {
    Label { label: Label, span: Option<Span> },
    ScopedLabel { label: ScopedLabel, span: Option<Span> },
}

impl Spanned for RBACAccessTarget {
    fn span(&self) -> Option<Span> {
        match self {
            RBACAccessTarget::Label { span, .. } => span.clone(),
            RBACAccessTarget::ScopedLabel { span, .. } => span.clone(),
        }
    }
}

impl fmt::Display for RBACAccessTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RBACAccessTarget::Label { label, span: _ } => fmt::Display::fmt(label, f),
            RBACAccessTarget::ScopedLabel { label, span: _ } => fmt::Display::fmt(label, f),
        }
    }
}
