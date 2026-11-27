use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};

use crate::model::Config;

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("cost_projection").join("config.json")
}

/// Load the config and the raw text it was parsed from.
pub fn load() -> Result<(Config, String)> {
    load_from(&config_path())
}

/// Atomically write the config, returning the text that was written.
pub fn save(cfg: &Config) -> Result<String> {
    save_to(&config_path(), cfg)
}

/// Raw contents of the config file, or `None` if it does not exist.
pub fn read_text() -> Result<Option<String>> {
    read_text_from(&config_path())
}

pub fn parse(text: &str) -> Result<Config> {
    let mut cfg: Config = serde_json::from_str(text)?;
    cfg.normalize();
    Ok(cfg)
}

fn read_text_from(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

/// Load the config from `path`, creating an empty one if it does not exist yet.
fn load_from(path: &Path) -> Result<(Config, String)> {
    match read_text_from(path)? {
        Some(text) => {
            let cfg = parse(&text).with_context(|| format!("parsing {}", path.display()))?;
            Ok((cfg, text))
        }
        None => {
            let cfg = Config::default();
            let text = save_to(path, &cfg)?;
            Ok((cfg, text))
        }
    }
}

/// Write to a temp file, flush it to disk, then rename it over the config.
fn save_to(path: &Path, cfg: &Config) -> Result<String> {
    let dir = path.parent().context("config path has no parent")?;
    fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    let tmp = path.with_extension("json.tmp");
    let mut json = serde_json::to_string_pretty(cfg)?;
    json.push('\n');
    {
        let mut file =
            fs::File::create(&tmp).with_context(|| format!("creating {}", tmp.display()))?;
        file.write_all(json.as_bytes())
            .and_then(|_| file.sync_all())
            .with_context(|| format!("writing {}", tmp.display()))?;
    }
    fs::rename(&tmp, path).with_context(|| format!("renaming to {}", path.display()))?;
    // Persist the rename itself; best effort, not every platform allows syncing a directory.
    if let Ok(d) = fs::File::open(dir) {
        let _ = d.sync_all();
    }
    Ok(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh, empty directory for one test.
    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "cost_projection_test_{}_{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sample() -> Config {
        serde_json::from_str(include_str!("fixtures/sample.json")).unwrap()
    }

    #[test]
    fn round_trip() {
        let dir = temp_dir("round_trip");
        let path = dir.join("sub").join("config.json");
        let mut cfg = sample();
        cfg.normalize();

        let written = save_to(&path, &cfg).unwrap();
        let (loaded, text) = load_from(&path).unwrap();
        assert_eq!(loaded, cfg);
        assert_eq!(text, written);
        assert!(!path.with_extension("json.tmp").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn missing_file_creates_default() {
        let dir = temp_dir("missing");
        let path = dir.join("config.json");
        let (cfg, text) = load_from(&path).unwrap();
        assert_eq!(cfg, Config::default());
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn invalid_file_is_left_alone() {
        let dir = temp_dir("invalid");
        let path = dir.join("config.json");
        let broken = "{ \"costs\": [ oops ] }";
        fs::write(&path, broken).unwrap();
        assert!(load_from(&path).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), broken);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn missing_file_reads_as_none() {
        let dir = temp_dir("read_none");
        assert!(read_text_from(&dir.join("nope.json")).unwrap().is_none());
        fs::remove_dir_all(dir).unwrap();
    }
}
