use anyhow::Result;
use domain::Alert;
use rusqlite::{Connection, params};

use crate::Storage;

const RETENTION_DAYS: u32 = 7;

pub struct QueuedAlert {
    pub id: i64,
    pub alert: Alert,
}

impl Storage {
    pub fn pending(&self, channel: &str, limit: u32) -> Result<Vec<QueuedAlert>> {
        let connection = self.connection.lock().unwrap();
        let mut statement = connection.prepare_cached(
            "SELECT id, payload FROM queue
             WHERE channel = ?1 AND state = 'pending'
             ORDER BY id LIMIT ?2",
        )?;
        let mut rows = statement.query(params![channel, limit])?;
        let mut alerts = Vec::new();

        while let Some(row) = rows.next()? {
            let payload: String = row.get(1)?;
            alerts.push(QueuedAlert {
                id: row.get(0)?,
                alert: serde_json::from_str(&payload)?,
            });
        }

        Ok(alerts)
    }

    pub fn mark_sent(&self, ids: &[i64]) -> Result<()> {
        self.set_state(ids, "sent")
    }

    pub fn mark_failed(&self, ids: &[i64]) -> Result<()> {
        self.set_state(ids, "failed")
    }

    pub fn delete_old_alerts(&self) -> Result<()> {
        let connection = self.connection.lock().unwrap();
        connection.execute(
            "DELETE FROM queue WHERE created_at < unixepoch() - ?1 * 86400",
            [RETENTION_DAYS],
        )?;

        Ok(())
    }

    fn set_state(&self, ids: &[i64], state: &str) -> Result<()> {
        let mut connection = self.connection.lock().unwrap();
        let transaction = connection.transaction()?;

        for id in ids {
            transaction.execute(
                "UPDATE queue SET state = ?1 WHERE id = ?2",
                params![state, id],
            )?;
        }
        transaction.commit()?;

        Ok(())
    }
}

pub fn add(connection: &Connection, channels: &[&str], alert: &Alert) -> Result<()> {
    let match_id = alert.game.id as i64;
    let payload = serde_json::to_string(alert)?;

    for channel in channels {
        connection.execute(
            "INSERT OR IGNORE INTO queue (channel, match_id, payload) VALUES (?1, ?2, ?3)",
            params![channel, match_id, payload],
        )?;
    }

    Ok(())
}
