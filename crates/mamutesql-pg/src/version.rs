//! `server_version_num` (e.g. 90622 = 9.6.22, 170002 = 17.2) and what each release offers.

use std::fmt;

pub const MIN_SUPPORTED: u32 = 90600;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ServerVersion(pub u32);

impl ServerVersion {
    pub fn parse(text: &str) -> Option<Self> {
        text.trim().parse::<u32>().ok().map(Self)
    }

    pub fn is_supported(self) -> bool {
        self.0 >= MIN_SUPPORTED
    }

    /// The `pg_sequences` view (and `CREATE SEQUENCE ... AS type`) arrived in 10.
    pub fn has_sequence_catalog(self) -> bool {
        self.0 >= 100_000
    }

    /// `pg_attribute.attidentity` (identity columns) arrived in 10.
    pub fn has_identity_columns(self) -> bool {
        self.0 >= 100_000
    }

    /// `pg_attribute.attgenerated` (stored generated columns) arrived in 12.
    pub fn has_generated_columns(self) -> bool {
        self.0 >= 120_000
    }

    /// `CREATE PROCEDURE` and `pg_proc.prokind` arrived in 11.
    pub fn has_procedures(self) -> bool {
        self.0 >= 110000
    }
}

/// 90622 -> "9.6.22"; 170002 -> "17.2" (PostgreSQL changed its numbering at 10).
impl fmt::Display for ServerVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let number = self.0;
        if number >= 100_000 {
            return write!(f, "{}.{}", number / 10_000, number % 10_000);
        }
        write!(
            f,
            "{}.{}.{}",
            number / 10_000,
            (number / 100) % 100,
            number % 100
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_gates_by_release() {
        let old = ServerVersion::parse(" 90622\n").unwrap();
        assert!(old.is_supported() && !old.has_procedures());
        let new = ServerVersion::parse("170002").unwrap();
        assert!(new.has_procedures());
        assert!(!old.has_identity_columns() && !old.has_generated_columns());
        assert!(
            ServerVersion(100_000).has_identity_columns()
                && !ServerVersion(110_000).has_generated_columns()
        );
        assert!(new.has_generated_columns());
        assert!(!ServerVersion(90500).is_supported());
        assert_eq!(ServerVersion::parse("9.6.22"), None);
        assert_eq!(old.to_string(), "9.6.22");
        assert_eq!(new.to_string(), "17.2");
    }
}
