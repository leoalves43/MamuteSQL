# HANDOFF (overwrite each session)
DONE: T1-T3 (params parser, connection model+alias, TOML book, keyring store verified live).
NEXT: T4 Postgres driver (tokio-postgres, min 9.6, Docker integration tests).
RISKS: rust toolchain absent; "BD Embras" holds a live password (git-ignored, keep it that way); PG 9.6 is EOL.
CONTEXT: brainstorm = owner wishes; ems-features.toon = inventory from official manual TOC; DataGrip is closed source (no repo to clone).
