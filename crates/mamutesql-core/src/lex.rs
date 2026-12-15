//! Lexical helpers shared by the SQL scanners: each `skip_*` returns the index just past the
//! construct that starts at the given byte (string, comment, dollar-quoted body...).

pub(crate) fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80
}

pub(crate) fn skip_run(bytes: &[u8], from: usize, byte: u8) -> usize {
    bytes[from..]
        .iter()
        .position(|&b| b != byte)
        .map_or(bytes.len(), |n| from + n)
}

/// `E'...'` strings honour backslash escapes; standard strings do not.
pub(crate) fn is_escape_string(bytes: &[u8], quote_at: usize) -> bool {
    let is_e = quote_at > 0 && matches!(bytes[quote_at - 1], b'E' | b'e');
    let before_is_name = quote_at > 1 && is_name_byte(bytes[quote_at - 2]);
    is_e && !before_is_name
}

pub(crate) fn skip_quoted(bytes: &[u8], open: usize, quote: u8, backslash_escapes: bool) -> usize {
    let mut at = open + 1;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' if backslash_escapes => at += 2,
            byte if byte == quote && bytes.get(at + 1) == Some(&quote) => at += 2,
            byte if byte == quote => return at + 1,
            _ => at += 1,
        }
    }
    bytes.len()
}

pub(crate) fn skip_line_comment(bytes: &[u8], from: usize) -> usize {
    bytes[from..]
        .iter()
        .position(|&b| b == b'\n')
        .map_or(bytes.len(), |n| from + n)
}

/// PostgreSQL block comments nest.
pub(crate) fn skip_block_comment(bytes: &[u8], open: usize) -> usize {
    let (mut depth, mut at) = (1, open + 2);
    while at + 1 < bytes.len() && depth > 0 {
        match (bytes[at], bytes[at + 1]) {
            (b'/', b'*') => (depth, at) = (depth + 1, at + 2),
            (b'*', b'/') => (depth, at) = (depth - 1, at + 2),
            _ => at += 1,
        }
    }
    if depth == 0 {
        at
    } else {
        bytes.len()
    }
}

/// `$tag$ ... $tag$` body; a lone `$1` is a positional parameter and is left alone.
pub(crate) fn skip_dollar_quote(bytes: &[u8], open: usize) -> usize {
    let tag_start = open + 1;
    if bytes.get(tag_start).is_some_and(u8::is_ascii_digit) {
        return open + 1;
    }
    let tag_len = bytes[tag_start..]
        .iter()
        .take_while(|&&b| is_name_byte(b))
        .count();
    let tag_end = tag_start + tag_len;
    if bytes.get(tag_end) != Some(&b'$') {
        return open + 1;
    }
    let tag = &bytes[open..=tag_end];
    let body = &bytes[tag_end + 1..];
    body.windows(tag.len())
        .position(|w| w == tag)
        .map_or(bytes.len(), |n| tag_end + 1 + n + tag.len())
}

/// Where the string, comment or dollar-quoted body starting at `at` ends; `None` for plain code.
pub(crate) fn skip_construct(bytes: &[u8], at: usize) -> Option<usize> {
    match bytes[at] {
        b'\'' => Some(skip_quoted(bytes, at, b'\'', is_escape_string(bytes, at))),
        b'"' => Some(skip_quoted(bytes, at, b'"', false)),
        b'-' if bytes.get(at + 1) == Some(&b'-') => Some(skip_line_comment(bytes, at)),
        b'/' if bytes.get(at + 1) == Some(&b'*') => Some(skip_block_comment(bytes, at)),
        b'$' => Some(skip_dollar_quote(bytes, at)).filter(|&next| next > at + 1),
        _ => None,
    }
}
