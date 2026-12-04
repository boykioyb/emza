//! M3-T04 / ADR-0031 section 1: no column of the account tables holds a token, an API key or
//! credential content. The columns are listed in full, so adding one means changing this test and
//! being asked why.
#![allow(clippy::expect_used)]

use emza_storage::{SCHEMA_VERSION, migrate_connection_to};
use rusqlite::Connection;

fn columns(c: &Connection, table: &str) -> Vec<String> {
    c.prepare("SELECT name FROM pragma_table_info(?1) ORDER BY cid")
        .expect("prepare")
        .query_map([table], |r| r.get(0))
        .expect("query")
        .map(|r| r.expect("row"))
        .collect()
}

#[test]
fn the_account_tables_have_no_column_for_a_credential() {
    let mut c = Connection::open_in_memory().expect("db");
    migrate_connection_to(&mut c, SCHEMA_VERSION).expect("migrate");
    let account = columns(&c, "account");
    assert_eq!(
        account,
        [
            "id",
            "provider",
            "label",
            "mode",
            "profile_ref",
            "status",
            "status_checked_ms",
            "created_ms",
            "version"
        ]
    );
    let model = columns(&c, "account_model");
    assert_eq!(
        model,
        [
            "account_id",
            "model_id",
            "source",
            "fetched_ms",
            "entitlement",
            "billing_note"
        ]
    );
    for name in account.iter().chain(model.iter()) {
        for word in ["token", "secret", "password", "credential", "key_value"] {
            assert!(
                !name.contains(word),
                "column {name} looks like a credential"
            );
        }
    }
}
