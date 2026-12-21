//! AC92: newer tools start their scripts with `SET transaction_timeout`, which servers older
//! than 17 reject. Only that line, and only in the settings block at the top, is removed.

/// First release that knows `transaction_timeout`, as `server_version_num`.
const KNOWS_TRANSACTION_TIMEOUT: u32 = 170_000;

/// Decides, line by line, what of a restore script reaches `psql`.
///
/// ```
/// let mut filter = mamutesql_backup::HeaderFilter::new(90_600);
/// assert!(!filter.keep(b"SET transaction_timeout = 0;\n"));
/// ```
#[derive(Debug, Clone)]
pub struct HeaderFilter {
    in_header: bool,
}

impl HeaderFilter {
    pub fn new(server_version: u32) -> Self {
        Self {
            in_header: server_version < KNOWS_TRANSACTION_TIMEOUT,
        }
    }

    /// Lines are bytes: a dump may hold text in any encoding.
    pub fn keep(&mut self, line: &[u8]) -> bool {
        if !self.in_header {
            return true;
        }
        let text = line.trim_ascii();
        if text.starts_with(b"SET transaction_timeout ") {
            return false;
        }
        self.in_header = is_header_line(text);
        true
    }
}

fn is_header_line(text: &[u8]) -> bool {
    const PREFIXES: [&[u8]; 4] = [
        b"--",
        b"SET ",
        b"SELECT pg_catalog.set_config(",
        b"\\restrict ",
    ];
    text.is_empty() || PREFIXES.iter().any(|prefix| text.starts_with(prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filtered(server: u32, script: &str) -> String {
        let mut filter = HeaderFilter::new(server);
        script
            .split_inclusive('\n')
            .filter(|line| filter.keep(line.as_bytes()))
            .collect()
    }

    const SCRIPT: &str = "--\r\n\\restrict abc\r\n\r\nSET lock_timeout = 0;\r\n\
        SET transaction_timeout = 0;\r\nSELECT pg_catalog.set_config('search_path', '', false);\r\n\
        COPY t (n) FROM stdin;\r\nSET transaction_timeout = 0;\r\n\\.\r\n";

    #[test]
    fn old_server_loses_only_the_header_line() {
        let out = filtered(90_622, SCRIPT);
        assert_eq!(out.matches("SET transaction_timeout").count(), 1);
        assert!(
            out.contains("stdin;\r\nSET transaction_timeout = 0;"),
            "data was changed"
        );
    }

    #[test]
    fn new_server_gets_the_script_untouched() {
        assert_eq!(filtered(170_000, SCRIPT), SCRIPT);
    }
}
