//! Where the client tools are and whether their version can serve a server.

use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Dump,
    Restore,
    Psql,
}

impl Tool {
    pub const ALL: [Tool; 3] = [Tool::Dump, Tool::Restore, Tool::Psql];

    pub fn name(self) -> &'static str {
        match self {
            Tool::Dump => "pg_dump",
            Tool::Restore => "pg_restore",
            Tool::Psql => "psql",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolError {
    Missing { path: PathBuf },
    TooOld { tool: u32, server: u32 },
}

impl fmt::Display for ToolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ToolError::Missing { path } => {
                write!(f, "expected a PostgreSQL program at {}", path.display())
            }
            ToolError::TooOld { tool, server } => write!(
                f,
                "pg_dump {} cannot back up a PostgreSQL {} server; use pg_dump {} or newer",
                label(*tool),
                label(*server),
                label(*server)
            ),
        }
    }
}

impl std::error::Error for ToolError {}

/// The folder holding the three programs: the bundled one, or one the user picked.
///
/// ```
/// let tools = mamutesql_backup::ToolDir::new("/usr/lib/MamuteSQL/pgtools");
/// assert!(tools.path(mamutesql_backup::Tool::Psql).to_string_lossy().contains("psql"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolDir(PathBuf);

impl ToolDir {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self(dir.into())
    }

    pub fn path(&self, tool: Tool) -> PathBuf {
        self.0
            .join(format!("{}{}", tool.name(), std::env::consts::EXE_SUFFIX))
    }

    /// Fails on the first program that is not in the folder.
    pub fn check(&self) -> Result<(), ToolError> {
        match Tool::ALL
            .map(|tool| self.path(tool))
            .into_iter()
            .find(|p| !p.is_file())
        {
            Some(path) => Err(ToolError::Missing { path }),
            None => Ok(()),
        }
    }
}

/// `pg_dump (PostgreSQL) 19.0 (Debian 19.0-1)` -> `190000`, in `server_version_num` form.
pub fn parse_version(output: &str) -> Option<u32> {
    let text = output
        .split("(PostgreSQL)")
        .nth(1)?
        .split_whitespace()
        .next()?;
    let mut parts = text.split(|c: char| !c.is_ascii_digit());
    let major: u32 = parts.next()?.parse().ok()?;
    let minor: u32 = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    Some(if major >= 10 {
        major * 10_000 + minor
    } else {
        major * 10_000 + minor * 100
    })
}

// The release line: 9.6 for 9.x servers, the major number from 10 on.
fn branch(version: u32) -> u32 {
    if version >= 100_000 {
        version / 10_000 * 10_000
    } else {
        version / 100 * 100
    }
}

fn label(version: u32) -> String {
    match version {
        100_000.. => (version / 10_000).to_string(),
        _ => format!("{}.{}", version / 10_000, version / 100 % 100),
    }
}

/// AC84: a `pg_dump` older than the server's release line is refused.
pub fn check_dump_version(tool: u32, server: u32) -> Result<(), ToolError> {
    if branch(tool) < branch(server) {
        return Err(ToolError::TooOld { tool, server });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_read_from_tool_output() {
        assert_eq!(parse_version("pg_dump (PostgreSQL) 19.0"), Some(190_000));
        assert_eq!(
            parse_version("psql (PostgreSQL) 9.6.22\n"),
            Some(90_622 / 100 * 100)
        );
        assert_eq!(
            parse_version("pg_restore (PostgreSQL) 19rc1"),
            Some(190_000)
        );
        assert_eq!(parse_version("not a tool"), None);
    }

    #[test]
    fn older_dump_is_refused_and_names_both_versions() {
        let error = check_dump_version(90_600, 170_002).unwrap_err().to_string();
        assert!(
            error.contains("pg_dump 9.6") && error.contains("PostgreSQL 17"),
            "{error}"
        );
        assert!(check_dump_version(170_000, 170_009).is_ok());
        assert!(check_dump_version(190_000, 90_622).is_ok());
    }

    #[test]
    fn a_folder_without_the_programs_is_reported() {
        let missing = ToolDir::new("no-such-folder").check().unwrap_err();
        assert!(missing.to_string().contains("pg_dump"), "{missing}");
    }
}
