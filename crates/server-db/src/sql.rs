//! Single-statement helpers for the writer connection and its savepoints.
//! Keep rusqlite errors intact so `OptionalExtension` and rollback still work.
use rusqlite::{Connection, Params, Result, Row, types::FromSql};

pub(crate) trait CachedSql {
    fn execute_cached(&self, sql: &str, params: impl Params) -> Result<usize>;

    fn row_cached<T>(
        &self,
        sql: &str,
        params: impl Params,
        read: impl FnOnce(&Row<'_>) -> Result<T>,
    ) -> Result<T>;

    fn column_cached<T: FromSql>(&self, sql: &str, params: impl Params) -> Result<T> {
        self.row_cached(sql, params, |r| r.get(0))
    }
}

impl CachedSql for Connection {
    fn execute_cached(&self, sql: &str, params: impl Params) -> Result<usize> {
        self.prepare_cached(sql)?.execute(params)
    }

    fn row_cached<T>(
        &self,
        sql: &str,
        params: impl Params,
        read: impl FnOnce(&Row<'_>) -> Result<T>,
    ) -> Result<T> {
        self.prepare_cached(sql)?.query_row(params, read)
    }
}

pub(crate) fn pair<A: FromSql, B: FromSql>(row: &Row<'_>) -> Result<(A, B)> {
    Ok((row.get(0)?, row.get(1)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::StatementStatus;

    #[test]
    fn statement_hits_rebind_parameters_across_rolled_back_savepoints() -> Result<()> {
        let mut db = Connection::open_in_memory()?;
        db.execute_batch("CREATE TABLE counter (id INTEGER PRIMARY KEY, n INTEGER NOT NULL)")?;
        let mut tx = db.transaction()?;
        let insert = "INSERT INTO counter VALUES(?, ?)";
        let read = "SELECT n FROM counter WHERE id=?";
        tx.execute_cached(insert, [1, 21])?;
        {
            let sp = tx.savepoint()?;
            sp.execute_cached(insert, [2, 22])?;
            assert_eq!(sp.column_cached::<i32>(read, [2])?, 22);
            sp.finish()?;
        }
        tx.execute_cached(insert, [2, 42])?;
        tx.commit()?;
        assert_eq!(db.column_cached::<i32>(read, [1])?, 21);
        assert_eq!(db.column_cached::<i32>(read, [2])?, 42);
        for sql in [insert, read] {
            assert_eq!(db.prepare_cached(sql)?.get_status(StatementStatus::Run), 3);
        }
        Ok(())
    }
}
