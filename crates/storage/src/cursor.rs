use anyhow::Result;
use rusqlite::{Connection, OptionalExtension};

use crate::Storage;

impl Storage {
    pub fn cursor(&self) -> Result<Option<u64>> {
        let connection = self.connection.lock().unwrap();
        let seq_num: Option<i64> = connection
            .query_row("SELECT seq_num FROM cursor", [], |row| row.get(0))
            .optional()?;

        Ok(seq_num.map(|value| value as u64))
    }
}

pub fn save(connection: &Connection, seq_num: u64) -> Result<()> {
    connection.execute(
        "INSERT OR REPLACE INTO cursor (id, seq_num) VALUES (0, ?1)",
        [seq_num as i64],
    )?;

    Ok(())
}
