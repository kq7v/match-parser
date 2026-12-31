mod cursor;
mod queue;

use std::{fs, path::Path, sync::Mutex};

use anyhow::Result;
use domain::Alert;
use rusqlite::Connection;

pub use queue::QueuedAlert;

const SCHEMA: &str = include_str!("schema.sql");
const DIRECTORY: &str = "data";
const FILE: &str = "state.db";

pub struct Storage {
    connection: Mutex<Connection>,
}

impl Storage {
    pub fn open() -> Result<Self> {
        fs::create_dir_all(DIRECTORY)?;

        let connection = Connection::open(Path::new(DIRECTORY).join(FILE))?;
        connection.execute_batch(SCHEMA)?;

        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    pub fn save_progress(&self, seq_num: u64, channels: &[&str], alerts: &[Alert]) -> Result<()> {
        let mut connection = self.connection.lock().unwrap();
        let transaction = connection.transaction()?;

        for alert in alerts {
            queue::add(&transaction, channels, alert)?;
        }
        cursor::save(&transaction, seq_num)?;
        transaction.commit()?;

        Ok(())
    }
}
