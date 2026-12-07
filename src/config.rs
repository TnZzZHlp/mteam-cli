use std::{
    env,
    ffi::OsStr,
    fs::{self, DirBuilder, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

const DEFAULT_BASE_URL: &str = "https://api.m-team.cc/api";
static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

#[derive(Default, Deserialize, Serialize)]
pub struct Config {
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub download_dir: Option<String>,
}

#[derive(Default)]
pub struct Overrides {
    pub api_key: Option<String>,
    pub base_url: Option<String>,
}

pub struct EffectiveConfig {
    pub api_key: Option<String>,
    pub base_url: String,
    pub download_dir: PathBuf,
}

impl Overrides {
    pub fn from_env() -> Self {
        Self {
            api_key: env::var("MTEAM_API_KEY").ok(),
            base_url: env::var("MTEAM_BASE_URL").ok(),
        }
    }
}

pub fn config_path() -> Result<PathBuf> {
    resolve_path(
        env::var_os("XDG_CONFIG_HOME").as_deref(),
        env::var_os("HOME").as_deref(),
    )
}

fn resolve_path(xdg: Option<&OsStr>, home: Option<&OsStr>) -> Result<PathBuf> {
    let base = match xdg.map(Path::new).filter(|path| path.is_absolute()) {
        Some(path) => path.to_path_buf(),
        None => Path::new(
            home.filter(|home| !home.is_empty())
                .context("未设置 HOME")?,
        )
        .join(".config"),
    };
    Ok(base.join("mteam-cli").join("config.toml"))
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let content = match fs::read_to_string(path) {
            Ok(content) => content,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => {
                return Err(error).with_context(|| format!("无法读取 {}", path.display()));
            }
        };

        toml::from_str(&content).map_err(|error| {
            let span = error.span().map_or_else(String::new, |span| {
                format!("（字节 {}–{}）", span.start, span.end)
            });
            anyhow::anyhow!("{} 中的 TOML 无效{span}", path.display())
        })
    }

    pub fn resolve(self, cli: Overrides, env: Overrides) -> EffectiveConfig {
        EffectiveConfig {
            api_key: cli.api_key.or(env.api_key).or(self.api_key),
            base_url: cli
                .base_url
                .or(env.base_url)
                .or(self.base_url)
                .unwrap_or_else(|| DEFAULT_BASE_URL.to_owned()),
            download_dir: self.download_dir.map_or_else(|| ".".into(), PathBuf::from),
        }
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        self.save_inner(path)
            .with_context(|| format!("无法保存配置到 {}", path.display()))
    }

    fn save_inner(&self, path: &Path) -> Result<()> {
        let content = toml::to_string(self)?;
        let directory = path.parent().context("配置文件必须位于应用配置目录中")?;

        let mut builder = DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        builder.mode(0o700);
        builder.create(directory)?;
        ensure!(
            fs::symlink_metadata(directory)?.is_dir(),
            "配置目录不能是符号链接"
        );
        #[cfg(unix)]
        fs::set_permissions(directory, fs::Permissions::from_mode(0o700))?;

        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);

        let (temp, mut file) = loop {
            let sequence = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
            let temp = directory.join(format!(".config.toml.{}.{sequence}", std::process::id()));
            match options.open(&temp) {
                Ok(file) => break (temp, file),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.into()),
            }
        };

        let written = (|| -> io::Result<()> {
            #[cfg(unix)]
            file.set_permissions(fs::Permissions::from_mode(0o600))?;
            file.write_all(content.as_bytes())?;
            file.sync_all()
        })();
        drop(file);

        let result = written.and_then(|()| fs::rename(&temp, path));
        if result.is_err() {
            let _ = fs::remove_file(temp);
        }
        result?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_absolute_xdg_without_home() {
        let xdg = Path::new(if cfg!(windows) { r"C:\xdg" } else { "/xdg" });
        assert_eq!(
            resolve_path(Some(xdg.as_os_str()), None).unwrap(),
            xdg.join("mteam-cli/config.toml"),
        );
    }

    #[test]
    fn falls_back_to_home_for_unset_empty_or_relative_xdg() {
        let home = Path::new(if cfg!(windows) {
            r"C:\home"
        } else {
            "/home/user"
        });
        for xdg in [None, Some(OsStr::new("")), Some(OsStr::new("relative"))] {
            assert_eq!(
                resolve_path(xdg, Some(home.as_os_str())).unwrap(),
                home.join(".config/mteam-cli/config.toml"),
            );
        }
        assert!(resolve_path(None, None).is_err());
    }

    #[test]
    fn saves_and_loads_private_config() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory =
            env::temp_dir().join(format!("mteam-config-{}-{unique}", std::process::id()));
        let path = directory.join("config.toml");

        assert!(Config::load(&path).unwrap().api_key.is_none());
        let mut config = Config {
            api_key: Some("private-test-key".into()),
            base_url: Some("https://example.com/api".into()),
            download_dir: Some("种子".into()),
        };
        config.save(&path).unwrap();

        #[cfg(unix)]
        {
            assert_eq!(
                fs::metadata(&directory).unwrap().permissions().mode() & 0o777,
                0o700
            );
            assert_eq!(
                fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o600
            );
            fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        }

        config.api_key = Some("updated-key".into());
        config.save(&path).unwrap();
        let loaded = Config::load(&path).unwrap();
        assert_eq!(loaded.api_key, config.api_key);
        assert_eq!(loaded.base_url, config.base_url);
        assert_eq!(loaded.download_dir, config.download_dir);

        #[cfg(unix)]
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn overrides_are_resolved_per_field() {
        let effective = Config {
            api_key: Some("stored".into()),
            base_url: Some("https://stored.example/api".into()),
            download_dir: Some("downloads".into()),
        }
        .resolve(
            Overrides {
                api_key: Some("from-cli".into()),
                base_url: None,
            },
            Overrides {
                api_key: Some("from-env".into()),
                base_url: Some("https://env.example/api".into()),
            },
        );
        assert_eq!(effective.api_key.as_deref(), Some("from-cli"));
        assert_eq!(effective.base_url, "https://env.example/api");
        assert_eq!(effective.download_dir, Path::new("downloads"));
    }

    #[test]
    fn uses_env_key_and_stored_url_when_not_overridden() {
        let config = Config {
            api_key: Some("stored".into()),
            base_url: Some("https://stored.example/api".into()),
            download_dir: None,
        };
        let effective = config.resolve(
            Overrides::default(),
            Overrides {
                api_key: Some("from-env".into()),
                base_url: None,
            },
        );
        assert_eq!(effective.api_key.as_deref(), Some("from-env"));
        assert_eq!(effective.base_url, "https://stored.example/api");
    }

    #[test]
    fn uses_defaults_without_overrides_or_stored_values() {
        let effective = Config::default().resolve(Overrides::default(), Overrides::default());
        assert_eq!(effective.base_url, DEFAULT_BASE_URL);
        assert!(effective.api_key.is_none());
        assert_eq!(effective.download_dir, Path::new("."));
    }
}
