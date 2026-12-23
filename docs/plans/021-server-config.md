# 021 — Plan. Approval gate waived by the owner 2026-12-23.
Delta: core builds the statements (pure); pg reads pg_settings/pg_hba and runs the save with rollback;
app commands open a short session per action; one dialog with two tabs.
Risks: a bad pg_hba locks everyone out (mitigated: backup, validate, new-connection probe, restore);
a bad shared_preload_libraries stops the next start (warned in the dialog).
- [x] C1 core: statements + tests
- [x] C2 pg: read, apply, hba save with rollback + integration test on 9.6 and 17
- [x] C3 app commands, dialog, Tools entry, mock, i18n
