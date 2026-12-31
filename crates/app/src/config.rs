use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use notify::{Messages, NotifyConfig};
use rules::RuleSet;
use serde::{Deserialize, de::DeserializeOwned};

const CONFIG_FILE: &str = "config/config.toml";
const MESSAGES_FILE: &str = "config/messages.toml";
const RULES_DIRECTORY: &str = "config/rules";

#[derive(Deserialize)]
pub struct Config {
    pub notify: NotifyConfig,
}

pub fn load_config() -> Result<Config> {
    let path = Path::new(CONFIG_FILE);
    let text = insert_env(&read_text(path)?)?;

    parse(path, &text)
}

pub fn load_messages() -> Result<Messages> {
    read_file(Path::new(MESSAGES_FILE))
}

pub fn load_rules() -> Result<RuleSet> {
    let mut configs = BTreeMap::new();

    for group in read_directory(Path::new(RULES_DIRECTORY))? {
        if !group.is_dir() {
            bail!("{} must be inside a group folder", group.display());
        }

        for file in read_directory(&group)? {
            let id = file.strip_prefix(RULES_DIRECTORY)?.with_extension("");
            configs.insert(id.display().to_string(), read_file(&file)?);
        }
    }

    RuleSet::new(configs)
}

fn read_directory(directory: &Path) -> Result<Vec<PathBuf>> {
    let entries =
        fs::read_dir(directory).with_context(|| format!("cannot read {}", directory.display()))?;
    let mut paths = Vec::new();

    for entry in entries {
        let entry = entry?;
        let is_hidden = entry.file_name().to_string_lossy().starts_with('.');

        if !is_hidden {
            paths.push(entry.path());
        }
    }

    Ok(paths)
}

fn read_file<T: DeserializeOwned>(path: &Path) -> Result<T> {
    parse(path, &read_text(path)?)
}

fn read_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))
}

fn parse<T: DeserializeOwned>(path: &Path, text: &str) -> Result<T> {
    toml::from_str(text).with_context(|| format!("invalid config {}", path.display()))
}

fn insert_env(text: &str) -> Result<String> {
    let mut result = String::new();
    let mut rest = text;

    while let Some((before, after)) = rest.split_once("${") {
        let (name, tail) = after.split_once('}').context("missing `}` in config")?;
        let value = env::var(name).with_context(|| format!("{name} is missing in .env"))?;

        result.push_str(before);
        result.push_str(&value);
        rest = tail;
    }
    result.push_str(rest);

    Ok(result)
}
