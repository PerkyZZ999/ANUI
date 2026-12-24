//! The consumer project: `anui.json` and the folders ANUI owns inside it.

use crate::contract::{Context, Diagnostic, Result, SCHEMA_VERSION, Target};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const CONFIG_FILE: &str = "anui.json";

/// Contents of `anui.json`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProjectConfig {
    pub schema_version: u32,
    pub target: Target,
    /// Folder for components and the theme. Defaults to `src/anui`, or `anui` for QML.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dir: Option<String>,
    /// Resolver file of the project's own design tokens. ANUI's tokens are used without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens: Option<String>,
    #[serde(default, skip_serializing_if = "AppConfig::is_empty")]
    pub app: AppConfig,
    #[serde(default, skip_serializing_if = "McpConfig::is_default")]
    pub mcp: McpConfig,
}

impl ProjectConfig {
    pub fn new(target: Target) -> Self {
        ProjectConfig {
            schema_version: SCHEMA_VERSION,
            target,
            dir: None,
            tokens: None,
            app: AppConfig::default(),
            mcp: McpConfig::default(),
        }
    }

    pub fn dir(&self) -> &str {
        self.dir.as_deref().unwrap_or(if self.target == Target::Qml { "anui" } else { "src/anui" })
    }
}

/// How to start the application. Commands themselves are fixed by ANUI, never configured.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AppConfig {
    /// QML: file to load. Defaults to `Main.qml`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<String>,
    /// RUNE: binary to run. Defaults to the only binary in the package.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bin: Option<String>,
}

impl AppConfig {
    fn is_empty(&self) -> bool {
        self.entry.is_none() && self.bin.is_none()
    }
}

/// What agents may do through the MCP server.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct McpConfig {
    /// Let programs build and start this project's own code to verify it.
    #[serde(default)]
    pub verify: bool,
}

impl McpConfig {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Clone, Debug)]
pub struct Project {
    pub root: PathBuf,
    pub config: ProjectConfig,
}

impl Project {
    pub fn open(root: &Path) -> Result<Project> {
        let root = root.canonicalize().context("project.missing", root.display())?;
        let path = root.join(CONFIG_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| {
            Diagnostic::new("project.missing", format!("cannot read {CONFIG_FILE}: {e}"))
                .subject(root.display().to_string())
                .fix("run `anui init --target <react|qml|rune>` or pass --workspace")
        })?;
        let config: ProjectConfig = serde_json::from_str(&text).context("project.invalid", CONFIG_FILE)?;
        check_version(config.schema_version, CONFIG_FILE)?;
        for path in [&config.dir, &config.tokens, &config.app.entry].into_iter().flatten() {
            crate::registry::check_relative(path)?;
        }
        Ok(Project { root, config })
    }

    /// Folder for one scenario's output, emptied first.
    pub fn fresh_run_dir(&self, scenario: &str) -> Result<PathBuf> {
        check_slug(scenario)?;
        let dir = self.root.join(".anui/runs").join(scenario);
        if dir.exists() {
            std::fs::remove_dir_all(&dir).context("io.write", dir.display())?;
        }
        std::fs::create_dir_all(&dir).context("io.write", dir.display())?;
        Ok(dir)
    }

    /// Path as the user would write it: relative to the project when inside it.
    pub fn relative(&self, path: &Path) -> String {
        path.strip_prefix(&self.root).unwrap_or(path).display().to_string()
    }
}

/// Files from another major version are refused, never guessed at.
pub fn check_version(found: u32, subject: &str) -> Result<()> {
    if found == SCHEMA_VERSION {
        return Ok(());
    }
    Err(Diagnostic::new("schema.version", format!("schemaVersion {found} is not supported; expected {SCHEMA_VERSION}"))
        .subject(subject)
        .fix("use a matching ANUI version")
        .into())
}

/// Names that become file names: lowercase letters, digits and single hyphens.
pub fn check_slug(s: &str) -> Result<()> {
    let ok = !s.is_empty()
        && s.len() <= 64
        && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--");
    if ok {
        return Ok(());
    }
    Err(Diagnostic::new("name.invalid", format!("`{s}` is not a valid name"))
        .subject(s)
        .fix("use lowercase letters, digits and single hyphens")
        .into())
}

/// Folder that holds `adapters/` and `registry/`.
pub fn anui_home() -> Result<PathBuf> {
    let candidates = std::env::var_os("ANUI_HOME").map(PathBuf::from).into_iter().chain(
        std::env::current_exe().ok().into_iter().flat_map(|p| p.ancestors().map(Path::to_path_buf).collect::<Vec<_>>()),
    );
    let built_from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    candidates.chain([built_from]).find(|p| p.join("adapters/react/driver.ts").is_file()).map_or_else(
        || {
            Err(Diagnostic::new("home.missing", "cannot find ANUI's adapters folder")
                .fix("set ANUI_HOME to the ANUI repository or installation")
                .into())
        },
        |p| p.canonicalize().context("home.missing", p.display()),
    )
}
