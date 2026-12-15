//! Role and grant scripts. Pure text for review; no password ever goes into a script because
//! scripts are kept in the query history: the script carries a comment telling the user how to
//! set one instead.
use crate::ddl::{qualified, Script, SCRIPT_NOTICE};
use crate::driver::ObjectKind;
use crate::identifiers::quote_identifier;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleDef {
    pub name: String,
    pub can_login: bool,
    pub superuser: bool,
    pub create_db: bool,
    pub create_role: bool,
    /// Roles this one is a member of (read from the catalog; edited through memberships).
    #[serde(default)]
    pub member_of: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum RoleOperation {
    Create {
        role: RoleDef,
    },
    Alter {
        before: RoleDef,
        after: RoleDef,
    },
    Drop {
        name: String,
    },
    Membership {
        role: String,
        member: String,
        grant: bool,
    },
}

pub fn role_script(operation: &RoleOperation) -> Result<Script, String> {
    let body = match operation {
        RoleOperation::Create { role } => create_role(role)?,
        RoleOperation::Alter { before, after } => alter_role(before, after)?,
        RoleOperation::Drop { name } => {
            format!("DROP ROLE {};\n-- Fails while the role still owns objects: REASSIGN OWNED / DROP OWNED first.\n", quote_name("role", name)?)
        }
        RoleOperation::Membership {
            role,
            member,
            grant,
        } => {
            let (verb, prep) = if *grant {
                ("GRANT", "TO")
            } else {
                ("REVOKE", "FROM")
            };
            format!(
                "{verb} {} {prep} {};\n",
                quote_name("role", role)?,
                quote_name("member", member)?
            )
        }
    };
    Ok(Script {
        sql: format!("{SCRIPT_NOTICE}\n{body}"),
        notes: Vec::new(),
    })
}

fn quote_name(what: &str, name: &str) -> Result<String, String> {
    if name.trim().is_empty() {
        return Err(format!("{what} name is blank; expected a role name"));
    }
    Ok(quote_identifier(name))
}

fn flags(role: &RoleDef) -> String {
    [
        if role.can_login { "LOGIN" } else { "NOLOGIN" },
        if role.superuser {
            "SUPERUSER"
        } else {
            "NOSUPERUSER"
        },
        if role.create_db {
            "CREATEDB"
        } else {
            "NOCREATEDB"
        },
        if role.create_role {
            "CREATEROLE"
        } else {
            "NOCREATEROLE"
        },
    ]
    .join(" ")
}

fn create_role(role: &RoleDef) -> Result<String, String> {
    let name = quote_name("role", &role.name)?;
    Ok(format!(
        "CREATE ROLE {name} {};\n-- Set the password separately (it is not stored here): ALTER ROLE {name} PASSWORD '<password>';\n",
        flags(role)
    ))
}

/// Only the flags that changed, so the script says exactly what it does.
fn alter_role(before: &RoleDef, after: &RoleDef) -> Result<String, String> {
    if before.name != after.name {
        return Err(format!(
            "renaming a role is not supported; {:?} -> {:?}",
            before.name, after.name
        ));
    }
    let changes: Vec<&str> = [
        (
            before.can_login != after.can_login,
            if after.can_login { "LOGIN" } else { "NOLOGIN" },
        ),
        (
            before.superuser != after.superuser,
            if after.superuser {
                "SUPERUSER"
            } else {
                "NOSUPERUSER"
            },
        ),
        (
            before.create_db != after.create_db,
            if after.create_db {
                "CREATEDB"
            } else {
                "NOCREATEDB"
            },
        ),
        (
            before.create_role != after.create_role,
            if after.create_role {
                "CREATEROLE"
            } else {
                "NOCREATEROLE"
            },
        ),
    ]
    .into_iter()
    .filter_map(|(changed, word)| changed.then_some(word))
    .collect();
    if changes.is_empty() {
        return Ok("-- No changes.\n".into());
    }
    Ok(format!(
        "ALTER ROLE {} {};\n",
        quote_name("role", &after.name)?,
        changes.join(" ")
    ))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Privilege {
    Select,
    Insert,
    Update,
    Delete,
    Truncate,
    References,
    Trigger,
    Usage,
}

impl Privilege {
    fn keyword(self) -> &'static str {
        match self {
            Self::Select => "SELECT",
            Self::Insert => "INSERT",
            Self::Update => "UPDATE",
            Self::Delete => "DELETE",
            Self::Truncate => "TRUNCATE",
            Self::References => "REFERENCES",
            Self::Trigger => "TRIGGER",
            Self::Usage => "USAGE",
        }
    }

    fn applies_to(self, kind: ObjectKind) -> bool {
        match kind {
            ObjectKind::Sequence => matches!(self, Self::Usage | Self::Select | Self::Update),
            ObjectKind::Table => self != Self::Usage,
            ObjectKind::View | ObjectKind::MaterializedView | ObjectKind::ForeignTable => {
                !matches!(self, Self::Usage | Self::Truncate | Self::References)
            }
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GrantRequest {
    pub schema: String,
    pub name: String,
    pub kind: ObjectKind,
    /// `None` means PUBLIC.
    pub grantee: Option<String>,
    pub privileges: Vec<Privilege>,
    pub grant: bool,
}

pub fn grant_script(request: &GrantRequest) -> Result<Script, String> {
    if request.privileges.is_empty() {
        return Err("no privilege chosen; expected at least one".into());
    }
    if let Some(bad) = request
        .privileges
        .iter()
        .find(|p| !p.applies_to(request.kind))
    {
        return Err(format!(
            "{} does not apply to {:?} {}.{}",
            bad.keyword(),
            request.kind,
            request.schema,
            request.name
        ));
    }
    let list: Vec<&str> = request.privileges.iter().map(|p| p.keyword()).collect();
    let target = if request.kind == ObjectKind::Sequence {
        "SEQUENCE"
    } else {
        "TABLE"
    };
    let grantee = match &request.grantee {
        Some(role) => quote_name("grantee", role)?,
        None => "PUBLIC".to_string(),
    };
    let (verb, prep) = if request.grant {
        ("GRANT", "TO")
    } else {
        ("REVOKE", "FROM")
    };
    let object = qualified(&request.schema, &request.name);
    Ok(Script {
        sql: format!(
            "{SCRIPT_NOTICE}\n{verb} {} ON {target} {object} {prep} {grantee};\n",
            list.join(", ")
        ),
        notes: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn role(name: &str) -> RoleDef {
        RoleDef {
            name: name.into(),
            can_login: true,
            superuser: false,
            create_db: false,
            create_role: false,
            member_of: vec![],
        }
    }

    fn script(operation: RoleOperation) -> String {
        role_script(&operation).unwrap().sql
    }

    #[test]
    fn create_lists_every_flag_and_never_contains_a_password() {
        let sql = script(RoleOperation::Create {
            role: role("app user"),
        });
        assert!(sql.contains("CREATE ROLE \"app user\" LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE;"));
        assert!(sql.contains("PASSWORD '<password>'"));
    }

    #[test]
    fn alter_names_only_the_changed_flags() {
        let mut after = role("a");
        after.create_db = true;
        after.can_login = false;
        let sql = script(RoleOperation::Alter {
            before: role("a"),
            after,
        });
        assert!(sql.contains("ALTER ROLE \"a\" NOLOGIN CREATEDB;"));
        let same = script(RoleOperation::Alter {
            before: role("a"),
            after: role("a"),
        });
        assert!(same.ends_with("-- No changes.\n"));
    }

    #[test]
    fn alter_refuses_a_rename_naming_both_values() {
        let error = role_script(&RoleOperation::Alter {
            before: role("a"),
            after: role("b"),
        })
        .unwrap_err();
        assert!(error.contains("\"a\"") && error.contains("\"b\""));
    }

    #[test]
    fn drop_and_membership_quote_names_and_reject_blanks() {
        assert!(script(RoleOperation::Drop { name: "x".into() }).contains("DROP ROLE \"x\";"));
        let grant = script(RoleOperation::Membership {
            role: "r".into(),
            member: "m".into(),
            grant: true,
        });
        assert!(grant.contains("GRANT \"r\" TO \"m\";"));
        let revoke = script(RoleOperation::Membership {
            role: "r".into(),
            member: "m".into(),
            grant: false,
        });
        assert!(revoke.contains("REVOKE \"r\" FROM \"m\";"));
        assert!(role_script(&RoleOperation::Drop { name: " ".into() }).is_err());
    }

    fn request(kind: ObjectKind, privileges: Vec<Privilege>) -> GrantRequest {
        GrantRequest {
            schema: "s".into(),
            name: "t".into(),
            kind,
            grantee: None,
            privileges,
            grant: true,
        }
    }

    #[test]
    fn grants_target_public_or_a_quoted_role_and_revoke_flips_the_verb() {
        let sql = grant_script(&request(
            ObjectKind::Table,
            vec![Privilege::Select, Privilege::Insert],
        ))
        .unwrap()
        .sql;
        assert!(sql.contains("GRANT SELECT, INSERT ON TABLE \"s\".\"t\" TO PUBLIC;"));
        let mut revoke = request(ObjectKind::Table, vec![Privilege::Delete]);
        revoke.grant = false;
        revoke.grantee = Some("bob".into());
        assert!(grant_script(&revoke)
            .unwrap()
            .sql
            .contains("REVOKE DELETE ON TABLE \"s\".\"t\" FROM \"bob\";"));
    }

    #[test]
    fn privileges_must_fit_the_object_kind() {
        assert!(
            grant_script(&request(ObjectKind::Sequence, vec![Privilege::Usage]))
                .unwrap()
                .sql
                .contains("ON SEQUENCE")
        );
        let error =
            grant_script(&request(ObjectKind::View, vec![Privilege::Truncate])).unwrap_err();
        assert!(error.contains("TRUNCATE") && error.contains("s.t"));
        assert!(grant_script(&request(ObjectKind::Table, vec![])).is_err());
    }
}
