//! SigmaOS pacman-conf — pacman configuration management.
//!
//! Manages pacman.conf settings, repositories, server mirrors, and
//! configuration options with JSON persistence.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PacmanConfError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Repository not found: {0}")]
    RepoNotFound(String),
    #[error("Option not found: {0}")]
    OptionNotFound(String),
}

/// SigLevel options.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SigLevel {
    Never,
    Optional,
    Required,
    Package,
    Database,
    DatabaseOptional,
}

/// Repository section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Repository {
    /// Repository name.
    pub name: String,
    /// SigLevel.
    pub sig_level: SigLevel,
    /// Usage (Install, Upgrade, All).
    pub usage: String,
    /// Server URLs.
    pub servers: Vec<String>,
    /// Enabled.
    pub enabled: bool,
}

/// Configuration option.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigOption {
    /// Option key.
    pub key: String,
    /// Option value.
    pub value: String,
    /// Section (global or repo-specific).
    pub section: String,
}

/// Pacman configuration state.
pub struct PacmanConf {
    /// Repositories.
    pub repositories: HashMap<String, Repository>,
    /// Configuration options.
    pub options: Vec<ConfigOption>,
    /// Config file path.
    pub config_path: PathBuf,
    /// State file path.
    pub state_path: PathBuf,
}

impl PacmanConf {
    pub fn new(config_path: PathBuf, state_path: PathBuf) -> Result<Self, PacmanConfError> {
        let mut repositories = HashMap::new();
        let mut options = Vec::new();

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                repositories: Vec<Repository>,
                options: Vec<ConfigOption>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for r in p.repositories {
                    repositories.insert(r.name.clone(), r);
                }
                options = p.options;
            }
        }

        Ok(Self {
            repositories,
            options,
            config_path,
            state_path,
        })
    }

    pub fn save(&self) -> Result<(), PacmanConfError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            repositories: Vec<&'a Repository>,
            options: &'a [ConfigOption],
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            repositories: self.repositories.values().collect(),
            options: &self.options,
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    pub fn add_repository(&mut self, repo: Repository) {
        self.repositories.insert(repo.name.clone(), repo);
    }

    pub fn remove_repository(&mut self, name: &str) -> Result<(), PacmanConfError> {
        self.repositories
            .remove(name)
            .ok_or_else(|| PacmanConfError::RepoNotFound(name.to_string()))?;
        Ok(())
    }

    pub fn add_option(&mut self, option: ConfigOption) {
        self.options.push(option);
    }

    pub fn remove_option(&mut self, key: &str) {
        self.options.retain(|o| o.key != key);
    }

    pub fn get_repository(&self, name: &str) -> Option<&Repository> {
        self.repositories.get(name)
    }

    pub fn get_option(&self, key: &str) -> Option<&ConfigOption> {
        self.options.iter().find(|o| o.key == key)
    }

    pub fn enabled_repositories(&self) -> Vec<&Repository> {
        self.repositories.values().filter(|r| r.enabled).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_conf_creation() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("pacman.conf");
        let state_path = temp_dir.path().join("pacman-conf.json");
        let conf = PacmanConf::new(config_path, state_path).unwrap();
        assert_eq!(conf.repositories.len(), 0);
    }

    #[test]
    fn test_add_repository() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("pacman.conf");
        let state_path = temp_dir.path().join("pacman-conf.json");
        let mut conf = PacmanConf::new(config_path, state_path).unwrap();
        let repo = Repository {
            name: "core".to_string(),
            sig_level: SigLevel::Required,
            usage: "Install Upgrade".to_string(),
            servers: vec!["https://sigmaos.org/core/$arch".to_string()],
            enabled: true,
        };
        conf.add_repository(repo);
        assert_eq!(conf.repositories.len(), 1);
    }

    #[test]
    fn test_add_option() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("pacman.conf");
        let state_path = temp_dir.path().join("pacman-conf.json");
        let mut conf = PacmanConf::new(config_path, state_path).unwrap();
        conf.add_option(ConfigOption {
            key: "HoldPkg".to_string(),
            value: "SigmaOS Linux".to_string(),
            section: "options".to_string(),
        });
        assert_eq!(conf.options.len(), 1);
    }

    #[test]
    fn test_enabled_repos() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("pacman.conf");
        let state_path = temp_dir.path().join("pacman-conf.json");
        let mut conf = PacmanConf::new(config_path, state_path).unwrap();
        conf.add_repository(Repository {
            name: "core".to_string(),
            sig_level: SigLevel::Required,
            usage: "Install Upgrade".to_string(),
            servers: vec![],
            enabled: true,
        });
        assert_eq!(conf.enabled_repositories().len(), 1);
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("pacman.conf");
        let state_path = temp_dir.path().join("pacman-conf.json");
        let mut conf = PacmanConf::new(config_path.clone(), state_path.clone()).unwrap();
        conf.add_repository(Repository {
            name: "core".to_string(),
            sig_level: SigLevel::Required,
            usage: "Install Upgrade".to_string(),
            servers: vec![],
            enabled: true,
        });
        conf.save().unwrap();
        let loaded = PacmanConf::new(config_path, state_path).unwrap();
        assert_eq!(loaded.repositories.len(), 1);
    }
}
