use super::*;

fn report(sql: &str, duration_ms: u64) -> SqlReport {
    SqlReport {
        origin: Origin::Editor,
        duration_ms,
        rows: Some(2),
        sql: sql.into(),
        error: None,
    }
}

#[test]
fn the_ring_drops_the_oldest_after_a_thousand() {
    let mut ring = SqlRing::default();
    for number in 0..(RING_CAPACITY + 5) {
        ring.push("c", 0, report(&format!("select {number}"), 1));
    }
    let kept = ring.entries();
    assert_eq!(kept.len(), RING_CAPACITY);
    assert_eq!(kept[0].sql, "select 5");
    assert_eq!(kept.last().map(|e| e.id), Some(1005));
}

#[test]
fn a_command_of_a_second_or_more_is_slow() {
    let mut ring = SqlRing::default();
    assert!(!ring.push("c", 0, report("a", SLOW_MS - 1)).slow);
    assert!(ring.push("c", 0, report("b", SLOW_MS)).slow);
}

#[test]
fn clear_empties_the_list_but_ids_keep_counting() {
    let mut ring = SqlRing::default();
    ring.push("c", 0, report("a", 1));
    ring.clear();
    assert!(ring.entries().is_empty());
    assert_eq!(ring.push("c", 0, report("b", 1)).id, 2);
}

#[test]
fn a_failure_keeps_the_server_message() {
    let mut ring = SqlRing::default();
    let failed = SqlReport {
        error: Some("ERROR: relation \"x\" does not exist".into()),
        rows: None,
        ..report("select * from x", 4)
    };
    assert!(ring
        .push("c", 0, failed)
        .error
        .unwrap()
        .contains("does not exist"));
}

#[test]
fn passwords_are_masked_in_every_spelling() {
    let cases = [
        (
            "create role a login password 'secret'",
            "create role a login password '********'",
        ),
        (
            "ALTER ROLE a ENCRYPTED PASSWORD E'se\\'cret'",
            "ALTER ROLE a ENCRYPTED PASSWORD '********'",
        ),
        (
            "alter user a password 'it''s' valid until 'x'",
            "alter user a password '********' valid until 'x'",
        ),
        (
            "alter role a password 'one'; alter role b password 'two'",
            "alter role a password '********'; alter role b password '********'",
        ),
    ];
    for (input, expected) in cases {
        assert_eq!(mask_passwords(input), expected, "input {input:?}");
    }
}

#[test]
fn other_text_with_the_word_is_left_alone() {
    let sql = "select password from users where password_hash = 'x'";
    assert_eq!(mask_passwords(sql), sql);
    assert_eq!(
        mask_passwords("alter role a password NULL"),
        "alter role a password NULL"
    );
}

#[test]
fn a_password_never_closed_is_masked_to_the_end() {
    assert_eq!(
        mask_passwords("alter role a password 'oops"),
        "alter role a password '********'"
    );
}

#[test]
fn the_ring_stores_the_masked_text_only() {
    let mut ring = SqlRing::default();
    let entry = ring.push("c", 0, report("alter role a password 'secret'", 1));
    assert!(!entry.sql.contains("secret"));
    assert!(!ring.entries()[0].sql.contains("secret"));
}

#[test]
fn masks_dollar_quoted_and_commented_passwords() {
    let cases = [
        (
            "create role a password $$s3cret$$",
            "create role a password '********'",
        ),
        (
            "create role a password $pw$s3$$cret$pw$ login",
            "create role a password '********' login",
        ),
        ("alter role a password$x$ 1", "alter role a password$x$ 1"),
        (
            "alter role a password'x'",
            "alter role a password'********'",
        ),
        (
            "alter role a password /* new */ 'x'",
            "alter role a password /* new */ '********'",
        ),
        (
            "alter role a password -- new\n 'x'",
            "alter role a password -- new\n '********'",
        ),
        (
            "alter role a password $$never closed",
            "alter role a password '********'",
        ),
        (
            "select password, $1 from users",
            "select password, $1 from users",
        ),
    ];
    for (sql, expected) in cases {
        assert_eq!(mask_passwords(sql), expected, "{sql}");
    }
}
