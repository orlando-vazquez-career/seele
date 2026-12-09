//! Embedded SQL migrations driven by `refinery`.
//!
//! New migrations go in `crates/seele-storage/src/migrations/` as
//! `V{N}__{description}.sql`. Refinery picks them up at compile time via
//! `embed_migrations!`.

use refinery::embed_migrations;

embed_migrations!("./src/migrations");

use crate::error::Result;

/// Run all pending migrations against `conn`.
pub fn run_pending(conn: &mut rusqlite::Connection) -> Result<()> {
    migrations::runner().run(conn)?;
    Ok(())
}

#[cfg(test)]
mod historical_checksum_tests {
    use super::migrations;

    #[test]
    fn embedded_migrations_match_existing_database_checksums() {
        let expected = [
            (1, 14_383_459_984_723_861_534_u64),
            (2, 14_461_818_790_338_576_010_u64),
            (3, 17_224_506_726_636_910_109_u64),
        ];
        let runner = migrations::runner();
        let mut actual: Vec<(u32, u64)> = runner
            .get_migrations()
            .iter()
            .filter(|migration| migration.version() <= 3)
            .map(|migration| (migration.version(), migration.checksum()))
            .collect();
        // The embed macro yields migrations in directory order, which varies by filesystem.
        actual.sort_unstable();
        assert_eq!(actual, expected);
    }

    #[test]
    fn migration_line_endings_match_historical_windows_database() {
        let cases = [
            (
                include_bytes!("V001__initial_schema.sql").as_slice(),
                8_132,
                189,
                0,
            ),
            (
                include_bytes!("V002__embeddings_meta.sql").as_slice(),
                1_622,
                28,
                28,
            ),
            (
                include_bytes!("V003__drop_user_prompts.sql").as_slice(),
                983,
                19,
                0,
            ),
        ];
        for (bytes, expected_len, expected_lf, expected_crlf) in cases {
            assert_eq!(bytes.len(), expected_len);
            assert_eq!(
                bytes.iter().filter(|&&byte| byte == b'\n').count(),
                expected_lf
            );
            assert_eq!(
                bytes.windows(2).filter(|pair| *pair == b"\r\n").count(),
                expected_crlf
            );
        }
    }
}
