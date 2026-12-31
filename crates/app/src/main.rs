mod config;
mod pipeline;
mod stats;

use std::{env, sync::Arc};

use anyhow::{Context, Result};
use collector::Collector;
use notify::Worker;
use storage::Storage;
use tokio::{signal::ctrl_c, task::JoinSet};
use tokio_util::sync::CancellationToken;
use tracing::info;
use tracing_subscriber::EnvFilter;

use crate::pipeline::Pipeline;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    init_logging();

    let config = config::load_config()?;
    let messages = Arc::new(config::load_messages()?);
    let rules = config::load_rules()?;
    let api_key = steam_api_key()?;

    let storage = Arc::new(Storage::open()?);
    let stop = CancellationToken::new();
    let mut workers = JoinSet::new();
    let mut channels = Vec::new();

    for integration in config.notify.integrations() {
        channels.push(integration.name());
        let worker = Worker::new(integration, messages.clone(), storage.clone());
        workers.spawn(worker.run(stop.clone()));
    }

    info!("enabled integrations: {channels:?}");

    let pipeline = Pipeline {
        collector: Collector::new(api_key)?,
        rules,
        messages,
        channels,
        storage,
    };

    let result = tokio::select! {
        result = pipeline.run() => result,
        result = shutdown_signal() => result,
    };

    info!("shutting down");
    stop.cancel();
    workers.join_all().await;

    result
}

fn steam_api_key() -> Result<String> {
    env::var("STEAM_API_KEY")
        .ok()
        .filter(|key| !key.is_empty())
        .context("STEAM_API_KEY is missing in .env")
}

fn init_logging() {
    let filter = EnvFilter::try_from_default_env().unwrap_or(EnvFilter::new("info"));

    tracing_subscriber::fmt().with_env_filter(filter).init();
}

async fn shutdown_signal() -> Result<()> {
    tokio::select! {
        result = ctrl_c() => result?,
        result = terminate_signal() => result?,
    }

    Ok(())
}

#[cfg(unix)]
async fn terminate_signal() -> Result<()> {
    use tokio::signal::unix::{SignalKind, signal};

    signal(SignalKind::terminate())?.recv().await;
    Ok(())
}

#[cfg(not(unix))]
async fn terminate_signal() -> Result<()> {
    std::future::pending().await
}
