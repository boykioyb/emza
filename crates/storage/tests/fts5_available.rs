//! M2-R2-32: the SQLite that `rusqlite` bundles must have FTS5, or the vault search cannot exist.
//! If this fails, the vault step stops: no feature or dependency is changed to make it pass.
#![allow(clippy::expect_used)]

use rusqlite::Connection;

#[test]
fn the_bundled_sqlite_has_fts5() {
    let c = Connection::open_in_memory().expect("db");
    c.execute_batch("CREATE VIRTUAL TABLE probe USING fts5(body);")
        .expect("this build of SQLite has FTS5");
}
