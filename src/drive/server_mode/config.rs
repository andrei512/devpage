//! What `devpage server` reads from the environment, checked before it
//! listens: a variable that is missing or malformed, or a `DEVPAGE_*` one
//! server mode doesn't read, stops it, named and never its value.

use std::collections::HashMap;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use devpage_core::cache::{Eviction, Lru};

/// The `DEVPAGE_*` variables other commands read: present in a shell that
/// also runs `devpage server`, they are not a mistake.
const OTHER_COMMANDS: &[&str] = &[
    "DEVPAGE_CONTEXT",
    "DEVPAGE_OPENAI_API_KEY",
    "DEVPAGE_AZURE_OPENAI_ENDPOINT",
    "DEVPAGE_AZURE_OPENAI_API_KEY",
    "DEVPAGE_VIDEO_MODEL",
    "DEVPAGE_UPDATE_REFERENCES",
    "DEVPAGE_CHROME_SANDBOX",
];

/// The variables server mode reads.
const SERVER: &[&str] = &[
    "DEVPAGE_HOST",
    "DEVPAGE_PORT",
    "DEVPAGE_METRICS_PORT",
    "DEVPAGE_BUCKET_URL",
    "DEVPAGE_DATA_DIR",
    "DEVPAGE_CACHE_MAX_BYTES",
    "DEVPAGE_CACHE_POLICY",
    "DEVPAGE_MEMORY_CACHE_VERSIONS",
    "DEVPAGE_MAX_UPLOAD_BYTES",
    "DEVPAGE_USER_HEADER",
    "DEVPAGE_VERSION_BAR",
];

/// The share of the volume under the data folder the cache may fill when
/// `DEVPAGE_CACHE_MAX_BYTES` doesn't say.
const VOLUME_SHARE_PERCENT: u64 = 80;

/// What `devpage server` reads from the environment.
#[derive(Debug, PartialEq)]
pub struct Config {
    /// The address the server listens on: `DEVPAGE_HOST`, or `127.0.0.1`.
    pub host: IpAddr,
    /// The port pages and the API are served on: `DEVPAGE_PORT`, or 3030.
    pub port: u16,
    /// The port `/metrics` is served on: `DEVPAGE_METRICS_PORT`, or 9030.
    pub metrics_port: u16,
    /// The folder the server keeps its SQLite store and its cache in:
    /// `DEVPAGE_DATA_DIR`, which must exist.
    pub data_dir: PathBuf,
    /// The bucket every version's zip is kept in: `DEVPAGE_BUCKET_URL`,
    /// trimmed.
    pub bucket_url: String,
    /// The cache's limit: `DEVPAGE_CACHE_MAX_BYTES`, or 80% of the volume.
    pub cache_max_bytes: u64,
    /// Which versions the cache evicts first: `DEVPAGE_CACHE_POLICY`, or `lru`.
    pub cache_policy: Policy,
    /// How many versions hold their router in memory:
    /// `DEVPAGE_MEMORY_CACHE_VERSIONS`, or 2,000.
    pub memory_cache_versions: usize,
    /// The largest publish's zip accepted: `DEVPAGE_MAX_UPLOAD_BYTES`, or 100
    /// MiB.
    pub max_upload_bytes: u64,
    /// The header naming each write's author; none, and writes are
    /// `anonymous`.
    pub user_header: Option<String>,
    /// Whether a page shows its version menu, its download button and, on an
    /// old version, the banner linking to the latest: `DEVPAGE_VERSION_BAR`,
    /// `on` unless it says `off`.
    pub version_bar: bool,
}

/// The eviction policies `DEVPAGE_CACHE_POLICY` names.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Policy {
    /// `lru`: the least recently used version first.
    Lru,
}

impl Policy {
    /// The eviction that carries the policy out.
    pub fn eviction(self) -> Box<dyn Eviction> {
        match self {
            Policy::Lru => Box::new(Lru),
        }
    }
}

impl Config {
    /// The configuration in the process's environment.
    pub fn from_env() -> Result<Config> {
        Config::from_vars(std::env::vars(), volume_size)
    }

    /// The configuration in `vars`, with `volume` the size of the volume a
    /// folder is on — or the first variable that is missing, malformed or
    /// not server mode's.
    pub fn from_vars(
        vars: impl IntoIterator<Item = (String, String)>,
        volume: impl Fn(&Path) -> std::io::Result<u64>,
    ) -> Result<Config> {
        let vars: HashMap<String, String> = vars.into_iter().collect();
        let mut unknown: Vec<&String> = vars
            .keys()
            .filter(|name| name.starts_with("DEVPAGE_"))
            .filter(|name| !SERVER.contains(&name.as_str()))
            .filter(|name| !OTHER_COMMANDS.contains(&name.as_str()))
            .collect();
        unknown.sort();
        if let Some(name) = unknown.first() {
            bail!("{name} is not a variable devpage server reads");
        }
        let get = |name: &str| vars.get(name).map(|v| v.trim()).filter(|v| !v.is_empty());
        let required = |name: &str| get(name).with_context(|| format!("{name} is not set"));

        let host = match get("DEVPAGE_HOST") {
            Some(text) => text
                .parse()
                .ok()
                .context("DEVPAGE_HOST is not an IP address")?,
            None => IpAddr::from([127, 0, 0, 1]),
        };
        let metrics_port = match get("DEVPAGE_METRICS_PORT") {
            Some(text) => text
                .parse()
                .ok()
                .context("DEVPAGE_METRICS_PORT is not a port")?,
            None => 9030,
        };
        let port = match get("DEVPAGE_PORT") {
            Some(text) => text.parse().ok().context("DEVPAGE_PORT is not a port")?,
            None => 3030,
        };
        // Read by `Bucket::open`, the one place it is parsed.
        let bucket_url = required("DEVPAGE_BUCKET_URL")?.to_string();
        let data_dir = PathBuf::from(required("DEVPAGE_DATA_DIR")?);
        if !data_dir.is_dir() {
            bail!("DEVPAGE_DATA_DIR is not a folder");
        }
        let cache_max_bytes = match get("DEVPAGE_CACHE_MAX_BYTES") {
            Some(text) => bytes(text)
                .ok()
                .filter(|&n| n > 0)
                .context("DEVPAGE_CACHE_MAX_BYTES is not a size")?,
            None => {
                let size = volume(&data_dir).context(
                    "DEVPAGE_CACHE_MAX_BYTES is not set, and the size of the volume \
                     under DEVPAGE_DATA_DIR can't be read",
                )?;
                size / 100 * VOLUME_SHARE_PERCENT
            }
        };
        let cache_policy = match get("DEVPAGE_CACHE_POLICY") {
            None | Some("lru") => Policy::Lru,
            Some(_) => bail!("DEVPAGE_CACHE_POLICY is not a policy: lru is the only one"),
        };
        let memory_cache_versions = match get("DEVPAGE_MEMORY_CACHE_VERSIONS") {
            Some(text) => text
                .parse()
                .ok()
                .filter(|&n| n > 0)
                .context("DEVPAGE_MEMORY_CACHE_VERSIONS is not a number of versions")?,
            None => 2000,
        };
        let max_upload_bytes = match get("DEVPAGE_MAX_UPLOAD_BYTES") {
            Some(text) => bytes(text)
                .ok()
                .filter(|&n| n > 0)
                .context("DEVPAGE_MAX_UPLOAD_BYTES is not a size")?,
            None => 100 << 20,
        };
        let user_header = match get("DEVPAGE_USER_HEADER") {
            Some(name) => {
                axum::http::HeaderName::try_from(name)
                    .ok()
                    .context("DEVPAGE_USER_HEADER is not a header name")?;
                Some(name.to_string())
            }
            None => None,
        };
        let version_bar = match get("DEVPAGE_VERSION_BAR") {
            None | Some("on") => true,
            Some("off") => false,
            Some(_) => bail!("DEVPAGE_VERSION_BAR is not on or off"),
        };
        Ok(Config {
            host,
            port,
            metrics_port,
            data_dir,
            bucket_url,
            cache_max_bytes,
            cache_policy,
            memory_cache_versions,
            max_upload_bytes,
            user_header,
            version_bar,
        })
    }
}

/// A server for tests: on 127.0.0.1 with the defaults, its data in
/// `data_dir` and its bucket the folder `bucket`, both created.
#[cfg(test)]
impl Config {
    pub fn local(data_dir: &Path, bucket: &Path, cache_max_bytes: u64) -> Config {
        std::fs::create_dir_all(data_dir).unwrap();
        std::fs::create_dir_all(bucket).unwrap();
        Config {
            host: IpAddr::from([127, 0, 0, 1]),
            port: 0,
            metrics_port: 0,
            data_dir: data_dir.to_path_buf(),
            bucket_url: url::Url::from_directory_path(bucket).unwrap().to_string(),
            cache_max_bytes,
            cache_policy: Policy::Lru,
            memory_cache_versions: 2000,
            max_upload_bytes: 100 << 20,
            user_header: None,
            version_bar: true,
        }
    }

    /// The folder a `file://` bucket keeps its objects in.
    pub fn bucket_folder(&self) -> PathBuf {
        url::Url::parse(&self.bucket_url)
            .unwrap()
            .to_file_path()
            .unwrap()
    }
}

/// `8GB`, `512MB`, `100KB` or a number of bytes.
pub fn bytes(text: &str) -> Result<u64> {
    let text = text.trim();
    let (number, unit) = match text.find(|c: char| !c.is_ascii_digit()) {
        Some(at) => text.split_at(at),
        None => (text, ""),
    };
    let scale: u64 = match unit.trim().to_ascii_uppercase().as_str() {
        "" | "B" => 1,
        "KB" => 1 << 10,
        "MB" => 1 << 20,
        "GB" => 1 << 30,
        "TB" => 1 << 40,
        _ => bail!("unknown unit"),
    };
    number
        .parse::<u64>()?
        .checked_mul(scale)
        .context("too large")
}

/// The size of the volume `folder` is on, in bytes.
#[cfg(unix)]
pub fn volume_size(folder: &Path) -> std::io::Result<u64> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(folder.as_os_str().as_bytes())
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `path` is a valid C string and `stat` a statvfs to fill.
    if unsafe { libc::statvfs(path.as_ptr(), &mut stat) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    #[allow(clippy::unnecessary_cast)]
    Ok(stat.f_blocks as u64 * stat.f_frsize as u64)
}

/// The size of the volume `folder` is on, in bytes.
#[cfg(windows)]
pub fn volume_size(folder: &Path) -> std::io::Result<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let path: Vec<u16> = folder.as_os_str().encode_wide().chain([0]).collect();
    let mut total = 0u64;
    // SAFETY: `path` is a NUL-terminated wide string and `total` a u64 to
    // fill; the two counts not asked for are null.
    let read = unsafe {
        GetDiskFreeSpaceExW(
            path.as_ptr(),
            std::ptr::null_mut(),
            &mut total,
            std::ptr::null_mut(),
        )
    };
    if read == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(total)
}

/// Elsewhere the volume's size is unknown: `DEVPAGE_CACHE_MAX_BYTES` must say.
#[cfg(not(any(unix, windows)))]
pub fn volume_size(_: &Path) -> std::io::Result<u64> {
    Err(std::io::Error::other("unsupported"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    fn data_dir() -> String {
        std::env::temp_dir().to_string_lossy().into_owned()
    }

    fn minimal(extra: &[(&str, &str)]) -> Vec<(String, String)> {
        let dir = data_dir();
        let mut all = vars(&[
            ("DEVPAGE_DATA_DIR", dir.as_str()),
            ("DEVPAGE_BUCKET_URL", "s3://docs/devpage"),
        ]);
        all.extend(vars(extra));
        all
    }

    fn gigabytes(n: u64) -> impl Fn(&Path) -> std::io::Result<u64> {
        move |_| Ok(n << 30)
    }

    #[test]
    fn the_defaults_fill_what_the_environment_leaves_out() {
        let config = Config::from_vars(minimal(&[]), gigabytes(10)).unwrap();
        assert_eq!(config.host, IpAddr::from([127, 0, 0, 1]));
        assert_eq!(config.port, 3030);
        assert_eq!(config.metrics_port, 9030);
        assert_eq!(config.cache_max_bytes, (10 << 30) / 100 * 80);
        assert_eq!(config.cache_policy, Policy::Lru);
        assert_eq!(config.memory_cache_versions, 2000);
        assert_eq!(config.max_upload_bytes, 100 << 20);
        assert_eq!(config.user_header, None);
        assert!(config.version_bar);
    }

    #[test]
    fn every_variable_is_read() {
        let config = Config::from_vars(
            minimal(&[
                ("DEVPAGE_HOST", "0.0.0.0"),
                ("DEVPAGE_PORT", "8080"),
                ("DEVPAGE_METRICS_PORT", "9100"),
                ("DEVPAGE_CACHE_MAX_BYTES", "8GB"),
                ("DEVPAGE_CACHE_POLICY", "lru"),
                ("DEVPAGE_MEMORY_CACHE_VERSIONS", "500"),
                ("DEVPAGE_MAX_UPLOAD_BYTES", "5MB"),
                ("DEVPAGE_USER_HEADER", "X-Forwarded-Email"),
                ("DEVPAGE_VERSION_BAR", "off"),
            ]),
            |_| panic!("the volume isn't asked when the limit is set"),
        )
        .unwrap();
        assert_eq!(config.host, IpAddr::from([0, 0, 0, 0]));
        assert_eq!(config.port, 8080);
        assert_eq!(config.metrics_port, 9100);
        assert_eq!(config.cache_max_bytes, 8 << 30);
        assert_eq!(config.memory_cache_versions, 500);
        assert_eq!(config.max_upload_bytes, 5 << 20);
        assert_eq!(config.user_header.as_deref(), Some("X-Forwarded-Email"));
        assert!(!config.version_bar);
    }

    /// Each failure names its variable and never echoes the value, which may
    /// be a secret pasted into the wrong one.
    #[test]
    fn a_missing_malformed_or_foreign_variable_stops_the_server_by_name() {
        let secret = "s3cr3t-value";
        let cases: Vec<(Vec<(String, String)>, &str)> = vec![
            (
                vars(&[("DEVPAGE_BUCKET_URL", "s3://b/p")]),
                "DEVPAGE_DATA_DIR is not set",
            ),
            (
                vars(&[("DEVPAGE_DATA_DIR", &data_dir())]),
                "DEVPAGE_BUCKET_URL is not set",
            ),
            (
                minimal(&[("DEVPAGE_PORT", secret)]),
                "DEVPAGE_PORT is not a port",
            ),
            (
                minimal(&[("DEVPAGE_METRICS_PORT", secret)]),
                "DEVPAGE_METRICS_PORT is not a port",
            ),
            (
                minimal(&[("DEVPAGE_HOST", secret)]),
                "DEVPAGE_HOST is not an IP address",
            ),
            (
                minimal(&[("DEVPAGE_CACHE_MAX_BYTES", secret)]),
                "DEVPAGE_CACHE_MAX_BYTES is not a size",
            ),
            (
                minimal(&[("DEVPAGE_CACHE_MAX_BYTES", "0")]),
                "DEVPAGE_CACHE_MAX_BYTES is not a size",
            ),
            (
                minimal(&[("DEVPAGE_MEMORY_CACHE_VERSIONS", secret)]),
                "DEVPAGE_MEMORY_CACHE_VERSIONS is not a number of versions",
            ),
            (
                minimal(&[("DEVPAGE_MEMORY_CACHE_VERSIONS", "0")]),
                "DEVPAGE_MEMORY_CACHE_VERSIONS is not a number of versions",
            ),
            (
                minimal(&[("DEVPAGE_MAX_UPLOAD_BYTES", secret)]),
                "DEVPAGE_MAX_UPLOAD_BYTES is not a size",
            ),
            (
                minimal(&[("DEVPAGE_CACHE_POLICY", secret)]),
                "DEVPAGE_CACHE_POLICY is not a policy: lru is the only one",
            ),
            (
                minimal(&[("DEVPAGE_USER_HEADER", "not a header")]),
                "DEVPAGE_USER_HEADER is not a header name",
            ),
            (
                minimal(&[("DEVPAGE_VERSION_BAR", secret)]),
                "DEVPAGE_VERSION_BAR is not on or off",
            ),
            (
                minimal(&[("DEVPAGE_BUKET_URL", secret)]),
                "DEVPAGE_BUKET_URL is not a variable devpage server reads",
            ),
            (
                vars(&[
                    ("DEVPAGE_DATA_DIR", "/no/such/folder"),
                    ("DEVPAGE_BUCKET_URL", "s3://b/p"),
                ]),
                "DEVPAGE_DATA_DIR is not a folder",
            ),
        ];
        for (vars, expected) in cases {
            let error = format!("{:#}", Config::from_vars(vars, gigabytes(1)).unwrap_err());
            assert_eq!(error, expected);
            assert!(!error.contains(secret));
        }
        // Without a limit, a volume whose size can't be read is a stop too.
        let error = Config::from_vars(minimal(&[]), |_| Err(std::io::Error::other("x")))
            .unwrap_err()
            .to_string();
        assert!(
            error.starts_with("DEVPAGE_CACHE_MAX_BYTES is not set"),
            "{error}"
        );
    }

    #[test]
    fn other_commands_variables_are_not_a_mistake() {
        let config = Config::from_vars(
            minimal(&[("DEVPAGE_CONTEXT", "work"), ("DEVPAGE_OPENAI_API_KEY", "k")]),
            gigabytes(1),
        );
        assert!(config.is_ok());
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn the_volume_under_a_folder_has_a_size() {
        assert!(volume_size(&std::env::temp_dir()).unwrap() > 0);
    }
}
