mod raw;

use anyhow::{Context, Result, bail};
use domain::Match;
use serde_json::Value;

use crate::raw::{RawMatch, Response};

const STATUS_OK: u32 = 1;

#[derive(Debug, Default)]
pub struct Batch {
    pub matches: Vec<Match>,
    pub received: usize,
    pub skipped: usize,
    pub last_seq_num: Option<u64>,
}

pub fn parse_batch(body: &[u8]) -> Result<Batch> {
    let raw_matches = parse_response(body)?;

    let mut batch = Batch {
        received: raw_matches.len(),
        last_seq_num: last_seq_num(&raw_matches),
        ..Batch::default()
    };

    for value in raw_matches {
        match serde_json::from_value::<RawMatch>(value) {
            Ok(raw) => batch.matches.push(raw.into()),
            Err(_) => batch.skipped += 1,
        }
    }

    Ok(batch)
}

pub fn parse_latest_seq_num(body: &[u8]) -> Result<u64> {
    let raw_matches = parse_response(body)?;
    last_seq_num(&raw_matches).context("Steam returned no matches")
}

fn parse_response(body: &[u8]) -> Result<Vec<Value>> {
    let response: Response = serde_json::from_slice(body)?;
    let result = response.result;

    let status = result.status.unwrap_or(STATUS_OK);
    if status != STATUS_OK {
        bail!("Steam status {status}: {}", result.status_detail);
    }

    Ok(result.matches)
}

fn last_seq_num(raw_matches: &[Value]) -> Option<u64> {
    raw_matches
        .iter()
        .filter_map(|raw| raw["match_seq_num"].as_u64())
        .max()
}
