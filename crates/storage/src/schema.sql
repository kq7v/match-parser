PRAGMA journal_mode = WAL;

CREATE TABLE IF NOT EXISTS cursor (
    id INTEGER PRIMARY KEY CHECK (id = 0),
    seq_num INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS queue (
    id INTEGER PRIMARY KEY,
    channel TEXT NOT NULL,
    match_id INTEGER NOT NULL,
    payload TEXT NOT NULL,
    state TEXT NOT NULL DEFAULT 'pending',
    created_at INTEGER NOT NULL DEFAULT (unixepoch()),
    UNIQUE (channel, match_id)
);

CREATE INDEX IF NOT EXISTS queue_state ON queue (channel, state, id);
