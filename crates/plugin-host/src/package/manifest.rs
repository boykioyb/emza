//! Parse and validate the `emza.toml` manifest, schema version 1 (ADR-0021).
//!
//! The manifest is untrusted, unsigned data. This module only decides whether the text is a
//! well-formed v1 manifest the host understands. It does not read files, check hashes, verify
//! signatures or decide what may run: those belong to staging and the lifecycle.
//!
//! Every failure is a typed [`ManifestError`] with a stable [`code`](ManifestError::code) and a
//! message that never echoes raw manifest content beyond a bounded field name. Keys the host does
//! not know are reported in [`ParsedManifest::warnings`], never silently dropped.

use semver::{Version, VersionReq};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};
use toml::{Table, Value};

/// File name of the manifest at the root of a package directory.
pub const MANIFEST_FILE: &str = "emza.toml";
/// Largest manifest accepted, in bytes (PROVISIONAL: no measurement behind the number).
pub const MAX_MANIFEST_BYTES: usize = 64 * 1024;

const SCHEMA_VERSION: i64 = 1;
const MAX_LABEL_BYTES: usize = 32;
const MAX_VERSION_BYTES: usize = 64;
const MAX_SDK_REQ_BYTES: usize = 64;
const MAX_PATH_BYTES: usize = 255;
const MAX_DESCRIPTION_BYTES: usize = 500;
const MAX_CAPABILITIES: usize = 64;
const MAX_CAPABILITY_BYTES: usize = 64;
const MAX_FILES: usize = 256;
const MAX_SETTINGS: usize = 64;
const MAX_SETTING_KEY_BYTES: usize = 48;
const MAX_TEXT_SETTING_BYTES: i64 = 4096;
const MAX_SIGNATURE_FIELD_BYTES: usize = 512;
const MAX_WARNINGS: usize = 32;
const MAX_WARNING_PATH_CHARS: usize = 64;
const SHA256_HEX_LEN: usize = 64;

const TOP_KEYS: &[&str] = &[
    "manifest_version",
    "id",
    "version",
    "sdk",
    "type",
    "provider_name",
    "account",
    "login_env",
    "login_command",
    "channels",
    "entrypoint",
    "description",
    "capabilities",
    "settings",
    "files",
    "signature",
];
const SETTING_KEYS: &[&str] = &[
    "key",
    "kind",
    "apply_mode",
    "description",
    "min",
    "max",
    "default",
    "max_len",
];
const FILE_KEYS: &[&str] = &["path", "sha256"];
const SIGNATURE_KEYS: &[&str] = &["algorithm", "key_id", "value"];

/// Why a manifest was refused. Messages are safe to show to a user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestError {
    /// More than [`MAX_MANIFEST_BYTES`].
    TooLarge {
        limit: usize,
    },
    NotUtf8,
    /// Not valid TOML (the parser's text is dropped; the line is kept when known).
    Syntax {
        line: Option<usize>,
    },
    MissingField {
        field: String,
    },
    InvalidField {
        field: String,
        reason: &'static str,
    },
    /// `manifest_version` is not one this host reads.
    ManifestVersionUnsupported {
        found: i64,
    },
    /// A well-formed `type` this host cannot run (everything but `provider` in M2).
    TypeUnsupported {
        found: String,
    },
    /// The package's `sdk` range does not contain the SDK version of this host.
    SdkIncompatible {
        required: String,
        host: u32,
    },
}

impl ManifestError {
    /// Stable machine-readable code.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::TooLarge { .. } => "manifest_too_large",
            Self::NotUtf8 => "manifest_not_utf8",
            Self::Syntax { .. } => "manifest_syntax",
            Self::MissingField { .. } => "manifest_missing_field",
            Self::InvalidField { .. } => "manifest_invalid_field",
            Self::ManifestVersionUnsupported { .. } => "manifest_version_unsupported",
            Self::TypeUnsupported { .. } => "type_unsupported",
            Self::SdkIncompatible { .. } => "sdk_incompatible",
        }
    }
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { limit } => write!(f, "manifest is larger than {limit} bytes"),
            Self::NotUtf8 => f.write_str("manifest is not valid UTF-8"),
            Self::Syntax { line: Some(line) } => {
                write!(f, "manifest is not valid TOML (line {line})")
            }
            Self::Syntax { line: None } => f.write_str("manifest is not valid TOML"),
            Self::MissingField { field } => write!(f, "manifest field `{field}` is missing"),
            Self::InvalidField { field, reason } => {
                write!(f, "manifest field `{field}` is invalid: {reason}")
            }
            Self::ManifestVersionUnsupported { found } => {
                write!(
                    f,
                    "manifest_version {found} is not supported (this host reads 1)"
                )
            }
            Self::TypeUnsupported { found } => {
                write!(f, "package type `{found}` is not supported by this host")
            }
            Self::SdkIncompatible { required, host } => write!(
                f,
                "package needs SDK `{required}`, this host speaks SDK {host}"
            ),
        }
    }
}

impl std::error::Error for ManifestError {}

/// Something odd that did not stop the parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestWarning {
    /// A key the v1 schema does not define, as a dotted path such as `settings[0].colour`.
    UnknownKey(String),
    /// More unknown keys exist than are listed.
    WarningsTruncated,
}

/// `<publisher>/<name>`, both kebab-case. Validated on construction.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PackageId {
    publisher: String,
    name: String,
}

impl PackageId {
    /// Parse `<publisher>/<name>`.
    ///
    /// # Errors
    /// A static reason when the text is not two valid labels joined by one `/`.
    pub fn parse(text: &str) -> Result<Self, &'static str> {
        let (publisher, name) = text.split_once('/').ok_or("expected <publisher>/<name>")?;
        if !valid_kebab(publisher) || !valid_kebab(name) {
            return Err("publisher and name are lowercase kebab-case, 1 to 32 bytes");
        }
        Ok(Self {
            publisher: publisher.to_owned(),
            name: name.to_owned(),
        })
    }

    #[must_use]
    pub fn publisher(&self) -> &str {
        &self.publisher
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for PackageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.publisher, self.name)
    }
}

/// What a package is. Only `provider` runs in M2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageType {
    Provider,
}

/// Release channel a package may run on. The manifest is a second condition, never a replacement
/// for the build/profile gate (ADR-0015 #7, ADR-0021).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Channel {
    Dev,
    Test,
    Stable,
}

impl Channel {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dev => "dev",
            Self::Test => "test",
            Self::Stable => "stable",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        match text {
            "dev" => Some(Self::Dev),
            "test" => Some(Self::Test),
            "stable" => Some(Self::Stable),
            _ => None,
        }
    }
}

/// When a changed setting takes effect. Mapping to the settings crate happens at the composition
/// root; this crate only carries the declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyMode {
    Instant,
    NextRequest,
    NextRun,
    Restart,
}

/// Type and constraints of one declared setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingKind {
    Integer { min: i64, max: i64, default: i64 },
    Boolean { default: bool },
    Text { max_len: u32, default: String },
}

/// One setting a package declares. The host prefixes `key` with the package id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingDecl {
    pub key: String,
    pub kind: SettingKind,
    pub apply_mode: ApplyMode,
    pub description: Option<String>,
}

/// One file the package claims to contain, with its SHA-256 (lowercase hex).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEntry {
    pub path: String,
    pub sha256: String,
}

/// Signature metadata. Parsed and bounded, never verified in M2 (M10-01).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    pub algorithm: String,
    pub key_id: String,
    pub value: String,
}

/// A validated v1 manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub id: PackageId,
    pub version: Version,
    /// Range of SDK protocol versions the package works with; it contains the host's SDK.
    pub sdk: VersionReq,
    pub package_type: PackageType,
    /// For a `provider`: the name the process announces in its `hello` line (`hello.provider`).
    /// The daemon accepts the session only when the two are equal (ADR-0021).
    pub provider_name: Option<String>,
    /// Whether the provider needs an isolated account profile before it may run (ADR-0031/0032).
    /// The default is `true`: a manifest that says nothing is fail-closed. Only a double such as the
    /// mock may declare `account = "none"`.
    pub needs_account: bool,
    /// Environment variable the user points at the account profile for manual sign-in.
    /// Not injected by this declaration itself; it is display metadata for onboarding.
    pub login_env: Option<String>,
    /// Provider sign-in command as simple argv words, without shell expansion or operators.
    pub login_command: Option<String>,
    pub channels: BTreeSet<Channel>,
    /// Relative path inside the package; listed in `files`.
    pub entrypoint: String,
    pub description: Option<String>,
    pub capabilities: BTreeSet<String>,
    pub settings: Vec<SettingDecl>,
    pub files: Vec<FileEntry>,
    pub signature: Option<Signature>,
}

impl Manifest {
    /// Whether the package may run on `channel` according to its own (unsigned) claim.
    #[must_use]
    pub fn allows_channel(&self, channel: Channel) -> bool {
        self.channels.contains(&channel)
    }
}

/// A manifest and what the parser noticed on the way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedManifest {
    pub manifest: Manifest,
    pub warnings: Vec<ManifestWarning>,
}

/// Capabilities `newer` asks for that `older` did not. A non-empty result means the update needs
/// the user's approval before it can run (ADR-0021, threat T02).
#[must_use]
pub fn added_capabilities<'a>(older: &Manifest, newer: &'a Manifest) -> Vec<&'a str> {
    newer
        .capabilities
        .iter()
        .filter(|capability| !older.capabilities.contains(*capability))
        .map(String::as_str)
        .collect()
}

/// Parse `input` as a v1 manifest and check it against the host's SDK protocol version.
///
/// Never panics. Cost is bounded by [`MAX_MANIFEST_BYTES`] and by the TOML parser's own nesting
/// limit.
///
/// # Errors
/// [`ManifestError`] for the first problem found.
pub fn parse_manifest(input: &[u8], host_sdk: u32) -> Result<ParsedManifest, ManifestError> {
    if input.len() > MAX_MANIFEST_BYTES {
        return Err(ManifestError::TooLarge {
            limit: MAX_MANIFEST_BYTES,
        });
    }
    let text = std::str::from_utf8(input).map_err(|_| ManifestError::NotUtf8)?;
    let table: Table = text.parse().map_err(|error: toml::de::Error| {
        let line = error
            .span()
            .and_then(|span| text.get(..span.start))
            .map(|head| head.bytes().filter(|byte| *byte == b'\n').count() + 1);
        ManifestError::Syntax { line }
    })?;

    let mut warnings = Warnings::default();
    warnings.unknown(&table, "", TOP_KEYS);

    match table.get("manifest_version") {
        None => return Err(missing("manifest_version")),
        Some(Value::Integer(SCHEMA_VERSION)) => {}
        Some(Value::Integer(found)) => {
            return Err(ManifestError::ManifestVersionUnsupported { found: *found });
        }
        Some(_) => return Err(invalid("manifest_version", "must be an integer")),
    }

    let id = PackageId::parse(required_str(&table, "id", "id")?)
        .map_err(|reason| invalid("id", reason))?;

    let version_text = required_str(&table, "version", "version")?;
    if version_text.len() > MAX_VERSION_BYTES {
        return Err(invalid("version", "too long"));
    }
    let version =
        Version::parse(version_text).map_err(|_| invalid("version", "not a SemVer version"))?;

    let sdk = parse_sdk(required_str(&table, "sdk", "sdk")?, host_sdk)?;

    let type_text = required_str(&table, "type", "type")?;
    if !valid_kebab(type_text) {
        return Err(invalid("type", "lowercase kebab-case, 1 to 32 bytes"));
    }
    let package_type = match type_text {
        "provider" => PackageType::Provider,
        other => {
            return Err(ManifestError::TypeUnsupported {
                found: other.to_owned(),
            });
        }
    };

    let provider_name = match package_type {
        PackageType::Provider => {
            let name = required_str(&table, "provider_name", "provider_name")?;
            if !valid_kebab(name) {
                return Err(invalid(
                    "provider_name",
                    "lowercase kebab-case, 1 to 32 bytes",
                ));
            }
            Some(name.to_owned())
        }
    };

    let needs_account = match table.get("account") {
        None => true,
        Some(toml::Value::String(value)) if value == "required" => true,
        Some(toml::Value::String(value)) if value == "none" => false,
        Some(toml::Value::String(_)) => {
            return Err(invalid("account", "must be `required` or `none`"));
        }
        Some(_) => return Err(invalid("account", "must be a string")),
    };

    let login_env = parse_login_env(&table)?;
    let login_command = parse_login_command(&table)?;
    if login_env.is_some() != login_command.is_some() {
        return Err(invalid(
            "login_command",
            "`login_env` and `login_command` must appear together",
        ));
    }

    let channels = parse_channels(&table)?;

    let entrypoint = required_str(&table, "entrypoint", "entrypoint")?;
    check_relative_path("entrypoint", entrypoint)?;

    let description =
        optional_bounded_str(&table, "description", "description", MAX_DESCRIPTION_BYTES)?;
    let capabilities = parse_capabilities(&table)?;
    let settings = parse_settings(&table, &mut warnings)?;
    let files = parse_files(&table, &mut warnings)?;
    if !files.iter().any(|file| file.path == entrypoint) {
        return Err(invalid("files", "must list the entrypoint"));
    }
    let signature = parse_signature(&table, &mut warnings)?;

    Ok(ParsedManifest {
        manifest: Manifest {
            id,
            version,
            sdk,
            package_type,
            provider_name,
            needs_account,
            login_env,
            login_command,
            channels,
            entrypoint: entrypoint.to_owned(),
            description,
            capabilities,
            settings,
            files,
            signature,
        },
        warnings: warnings.finish(),
    })
}

#[derive(Default)]
struct Warnings {
    list: Vec<ManifestWarning>,
    truncated: bool,
}

impl Warnings {
    fn unknown(&mut self, table: &Table, prefix: &str, known: &[&str]) {
        for key in table.keys().filter(|key| !known.contains(&key.as_str())) {
            if self.list.len() >= MAX_WARNINGS {
                self.truncated = true;
                return;
            }
            let path = if prefix.is_empty() {
                key.clone()
            } else {
                format!("{prefix}.{key}")
            };
            self.list.push(ManifestWarning::UnknownKey(
                path.chars().take(MAX_WARNING_PATH_CHARS).collect(),
            ));
        }
    }

    fn finish(mut self) -> Vec<ManifestWarning> {
        if self.truncated {
            self.list.push(ManifestWarning::WarningsTruncated);
        }
        self.list
    }
}

fn missing(field: &str) -> ManifestError {
    ManifestError::MissingField {
        field: field.to_owned(),
    }
}

fn invalid(field: &str, reason: &'static str) -> ManifestError {
    ManifestError::InvalidField {
        field: field.to_owned(),
        reason,
    }
}

fn required_str<'a>(table: &'a Table, key: &str, field: &str) -> Result<&'a str, ManifestError> {
    match table.get(key) {
        None => Err(missing(field)),
        Some(Value::String(text)) => Ok(text),
        Some(_) => Err(invalid(field, "must be a string")),
    }
}

fn optional_str<'a>(
    table: &'a Table,
    key: &str,
    field: &str,
) -> Result<Option<&'a str>, ManifestError> {
    match table.get(key) {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(_) => Err(invalid(field, "must be a string")),
    }
}

fn optional_bounded_str(
    table: &Table,
    key: &str,
    field: &str,
    max_bytes: usize,
) -> Result<Option<String>, ManifestError> {
    match optional_str(table, key, field)? {
        None => Ok(None),
        Some(text) if text.len() > max_bytes => Err(invalid(field, "too long")),
        Some(text) if text.chars().any(char::is_control) => {
            Err(invalid(field, "must not contain control characters"))
        }
        Some(text) => Ok(Some(text.to_owned())),
    }
}

fn array<'a>(table: &'a Table, key: &str) -> Result<Option<&'a [Value]>, ManifestError> {
    match table.get(key) {
        None => Ok(None),
        Some(Value::Array(items)) => Ok(Some(items)),
        Some(_) => Err(invalid(key, "must be an array")),
    }
}

fn parse_sdk(text: &str, host_sdk: u32) -> Result<VersionReq, ManifestError> {
    if text.len() > MAX_SDK_REQ_BYTES {
        return Err(invalid("sdk", "too long"));
    }
    let req = VersionReq::parse(text).map_err(|_| invalid("sdk", "not a SemVer range"))?;
    // `*` and the empty range match every SDK: a package must name what it was built against.
    if req.comparators.is_empty() {
        return Err(invalid("sdk", "must bound the SDK versions"));
    }
    let host = Version::new(u64::from(host_sdk), 0, 0);
    if !req.matches(&host) {
        return Err(ManifestError::SdkIncompatible {
            required: text.to_owned(),
            host: host_sdk,
        });
    }
    Ok(req)
}

fn parse_login_env(table: &Table) -> Result<Option<String>, ManifestError> {
    let Some(value) = table.get("login_env") else {
        return Ok(None);
    };
    let Value::String(name) = value else {
        return Err(invalid("login_env", "must be a string"));
    };
    match name.as_str() {
        "CLAUDE_CONFIG_DIR" | "CODEX_HOME" => Ok(Some(name.clone())),
        _ => Err(invalid(
            "login_env",
            "must be a profile variable the host may inject",
        )),
    }
}

fn parse_login_command(table: &Table) -> Result<Option<String>, ManifestError> {
    let Some(value) = table.get("login_command") else {
        return Ok(None);
    };
    let Value::String(command) = value else {
        return Err(invalid("login_command", "must be a string"));
    };
    let valid = !command.is_empty()
        && command.len() <= 256
        && command.split_whitespace().count() >= 2
        && command
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.' | '/'));
    if valid {
        Ok(Some(command.clone()))
    } else {
        Err(invalid(
            "login_command",
            "must be simple argv words without shell operators",
        ))
    }
}

fn parse_channels(table: &Table) -> Result<BTreeSet<Channel>, ManifestError> {
    let items = array(table, "channels")?.ok_or_else(|| missing("channels"))?;
    if items.is_empty() {
        return Err(invalid("channels", "must not be empty"));
    }
    let mut channels = BTreeSet::new();
    for item in items {
        let Value::String(text) = item else {
            return Err(invalid("channels", "entries must be strings"));
        };
        let channel = Channel::parse(text)
            .ok_or_else(|| invalid("channels", "entries are dev, test or stable"))?;
        if !channels.insert(channel) {
            return Err(invalid("channels", "duplicate entry"));
        }
    }
    Ok(channels)
}

fn parse_capabilities(table: &Table) -> Result<BTreeSet<String>, ManifestError> {
    let Some(items) = array(table, "capabilities")? else {
        return Ok(BTreeSet::new());
    };
    if items.len() > MAX_CAPABILITIES {
        return Err(invalid("capabilities", "too many entries"));
    }
    let mut capabilities = BTreeSet::new();
    for item in items {
        let Value::String(text) = item else {
            return Err(invalid("capabilities", "entries must be strings"));
        };
        if !valid_capability(text) {
            return Err(invalid(
                "capabilities",
                "entries are dotted lowercase names such as `provider.run`",
            ));
        }
        if !capabilities.insert(text.clone()) {
            return Err(invalid("capabilities", "duplicate entry"));
        }
    }
    Ok(capabilities)
}

fn parse_settings(
    table: &Table,
    warnings: &mut Warnings,
) -> Result<Vec<SettingDecl>, ManifestError> {
    let Some(items) = array(table, "settings")? else {
        return Ok(Vec::new());
    };
    if items.len() > MAX_SETTINGS {
        return Err(invalid("settings", "too many entries"));
    }
    let mut keys = BTreeSet::new();
    let mut settings = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        let field = format!("settings[{index}]");
        let Value::Table(entry) = item else {
            return Err(invalid(&field, "must be a table"));
        };
        warnings.unknown(entry, &field, SETTING_KEYS);
        let setting = parse_setting(entry, &field)?;
        if !keys.insert(setting.key.clone()) {
            return Err(invalid(&field, "duplicate key"));
        }
        settings.push(setting);
    }
    Ok(settings)
}

fn parse_setting(entry: &Table, field: &str) -> Result<SettingDecl, ManifestError> {
    let sub = |name: &str| format!("{field}.{name}");
    let key = required_str(entry, "key", &sub("key"))?;
    if !valid_setting_key(key) {
        return Err(invalid(
            &sub("key"),
            "lowercase letters, digits, `_` or `-`, starting with a letter",
        ));
    }
    let apply_mode = match required_str(entry, "apply_mode", &sub("apply_mode"))? {
        "instant" => ApplyMode::Instant,
        "next_request" => ApplyMode::NextRequest,
        "next_run" => ApplyMode::NextRun,
        "restart" => ApplyMode::Restart,
        _ => {
            return Err(invalid(
                &sub("apply_mode"),
                "instant, next_request, next_run or restart",
            ));
        }
    };
    let kind = match required_str(entry, "kind", &sub("kind"))? {
        "integer" => {
            let min = int_field(entry, "min", &sub("min"))?;
            let max = int_field(entry, "max", &sub("max"))?;
            let default = int_field(entry, "default", &sub("default"))?;
            if min > max || !(min..=max).contains(&default) {
                return Err(invalid(field, "need min <= default <= max"));
            }
            SettingKind::Integer { min, max, default }
        }
        "boolean" => match entry.get("default") {
            Some(Value::Boolean(default)) => SettingKind::Boolean { default: *default },
            None => return Err(missing(&sub("default"))),
            Some(_) => return Err(invalid(&sub("default"), "must be a boolean")),
        },
        "text" => {
            let max_len = int_field(entry, "max_len", &sub("max_len"))?;
            if !(1..=MAX_TEXT_SETTING_BYTES).contains(&max_len) {
                return Err(invalid(&sub("max_len"), "between 1 and 4096"));
            }
            let default = required_str(entry, "default", &sub("default"))?;
            if i64::try_from(default.len()).map_or(true, |len| len > max_len) {
                return Err(invalid(&sub("default"), "longer than max_len"));
            }
            SettingKind::Text {
                max_len: u32::try_from(max_len)
                    .map_err(|_| invalid(&sub("max_len"), "too large"))?,
                default: default.to_owned(),
            }
        }
        _ => return Err(invalid(&sub("kind"), "integer, boolean or text")),
    };
    let description = optional_bounded_str(
        entry,
        "description",
        &sub("description"),
        MAX_DESCRIPTION_BYTES,
    )?;
    Ok(SettingDecl {
        key: key.to_owned(),
        kind,
        apply_mode,
        description,
    })
}

fn int_field(entry: &Table, key: &str, field: &str) -> Result<i64, ManifestError> {
    match entry.get(key) {
        None => Err(missing(field)),
        Some(Value::Integer(value)) => Ok(*value),
        Some(_) => Err(invalid(field, "must be an integer")),
    }
}

fn parse_files(table: &Table, warnings: &mut Warnings) -> Result<Vec<FileEntry>, ManifestError> {
    let items = array(table, "files")?.ok_or_else(|| missing("files"))?;
    if items.is_empty() || items.len() > MAX_FILES {
        return Err(invalid("files", "between 1 and 256 entries"));
    }
    let mut seen = BTreeMap::new();
    let mut files = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        let field = format!("files[{index}]");
        let Value::Table(entry) = item else {
            return Err(invalid(&field, "must be a table"));
        };
        warnings.unknown(entry, &field, FILE_KEYS);
        let path = required_str(entry, "path", &format!("{field}.path"))?;
        check_relative_path(&format!("{field}.path"), path)?;
        let sha256 = required_str(entry, "sha256", &format!("{field}.sha256"))?;
        if sha256.len() != SHA256_HEX_LEN
            || !sha256
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(invalid(
                &format!("{field}.sha256"),
                "64 lowercase hexadecimal digits",
            ));
        }
        if seen.insert(path, ()).is_some() {
            return Err(invalid(&field, "duplicate path"));
        }
        files.push(FileEntry {
            path: path.to_owned(),
            sha256: sha256.to_owned(),
        });
    }
    Ok(files)
}

fn parse_signature(
    table: &Table,
    warnings: &mut Warnings,
) -> Result<Option<Signature>, ManifestError> {
    let entry = match table.get("signature") {
        None => return Ok(None),
        Some(Value::Table(entry)) => entry,
        Some(_) => return Err(invalid("signature", "must be a table")),
    };
    warnings.unknown(entry, "signature", SIGNATURE_KEYS);
    let field = |key: &str| -> Result<String, ManifestError> {
        let name = format!("signature.{key}");
        let text = required_str(entry, key, &name)?;
        if text.is_empty() || text.len() > MAX_SIGNATURE_FIELD_BYTES {
            return Err(invalid(&name, "between 1 and 512 bytes"));
        }
        if text.chars().any(char::is_control) {
            return Err(invalid(&name, "must not contain control characters"));
        }
        Ok(text.to_owned())
    };
    Ok(Some(Signature {
        algorithm: field("algorithm")?,
        key_id: field("key_id")?,
        value: field("value")?,
    }))
}

/// A package-relative path: forward slashes, normal components only, no `.`/`..`, no empty
/// component, no absolute path or drive prefix, no backslash or NUL. Symlinks are a file-system
/// question for staging (R2-43), not decidable from text.
fn check_relative_path(field: &str, path: &str) -> Result<(), ManifestError> {
    if path.is_empty() || path.len() > MAX_PATH_BYTES {
        return Err(invalid(field, "between 1 and 255 bytes"));
    }
    if path.starts_with('/') || path.contains('\\') || path.contains('\0') || path.contains(':') {
        return Err(invalid(
            field,
            "must be a relative path with `/` separators",
        ));
    }
    for part in path.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return Err(invalid(field, "empty, `.` and `..` components are refused"));
        }
        if part.chars().any(char::is_control) {
            return Err(invalid(field, "must not contain control characters"));
        }
    }
    Ok(())
}

fn valid_kebab(value: &str) -> bool {
    let bytes = value.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= MAX_LABEL_BYTES
        && bytes[0].is_ascii_lowercase()
        && bytes[bytes.len() - 1] != b'-'
        && !value.contains("--")
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-')
}

fn valid_setting_key(value: &str) -> bool {
    let bytes = value.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= MAX_SETTING_KEY_BYTES
        && bytes[0].is_ascii_lowercase()
        && bytes.iter().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-')
        })
}

fn valid_capability(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_CAPABILITY_BYTES
        && value.split('.').all(|segment| {
            let bytes = segment.as_bytes();
            !bytes.is_empty()
                && bytes[0].is_ascii_lowercase()
                && bytes.iter().all(|byte| {
                    byte.is_ascii_lowercase()
                        || byte.is_ascii_digit()
                        || matches!(byte, b'_' | b'-')
                })
        })
}

#[cfg(test)]
mod tests {
    //! Smoke checks only. The acceptance and hostile-input suites land in the test phase of
    //! ADR-0028 (R2-41 evidence column).
    use super::*;

    const SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    fn valid() -> String {
        format!(
            r#"
manifest_version = 1
id = "acme/echo"
version = "1.2.3"
sdk = "^1"
type = "provider"
provider_name = "echo"
channels = ["dev", "test"]
entrypoint = "bin/echo"
capabilities = ["provider.run"]
extra = 1

[[files]]
path = "bin/echo"
sha256 = "{SHA}"

[[settings]]
key = "greeting"
kind = "text"
max_len = 16
default = "hi"
apply_mode = "next_run"
"#
        )
    }

    #[test]
    fn smoke_valid_manifest_parses_and_reports_unknown_key() {
        let parsed = parse_manifest(valid().as_bytes(), 1).expect("valid");
        assert_eq!(parsed.manifest.id.to_string(), "acme/echo");
        assert_eq!(
            parsed.warnings,
            vec![ManifestWarning::UnknownKey("extra".into())]
        );
    }

    #[test]
    fn login_metadata_parses_only_as_one_safe_pair() {
        let base = valid().replace(
            "channels = [\"dev\", \"test\"]",
            "login_env = \"CLAUDE_CONFIG_DIR\"\nlogin_command = \"claude auth login\"\nchannels = [\"dev\", \"test\"]",
        );
        let parsed = parse_manifest(base.as_bytes(), 1).expect("valid login metadata");
        assert_eq!(
            parsed.manifest.login_env.as_deref(),
            Some("CLAUDE_CONFIG_DIR")
        );
        assert_eq!(
            parsed.manifest.login_command.as_deref(),
            Some("claude auth login")
        );

        for replacement in [
            "login_env = \"HOME\"",
            "login_command = \"claude auth login\"",
            "login_env = \"CLAUDE_CONFIG_DIR\"\nlogin_command = \"claude auth login; rm -rf /\"",
        ] {
            let text = valid().replace(
                "channels = [\"dev\", \"test\"]",
                &format!("{replacement}\nchannels = [\"dev\", \"test\"]"),
            );
            assert_eq!(
                parse_manifest(text.as_bytes(), 1).unwrap_err().code(),
                "manifest_invalid_field",
                "{replacement}"
            );
        }
    }

    #[test]
    fn smoke_refusals_have_stable_codes() {
        let code = |text: String, sdk| parse_manifest(text.as_bytes(), sdk).unwrap_err().code();
        assert_eq!(code(valid(), 2), "sdk_incompatible");
        assert_eq!(
            code(valid().replace("provider\"", "skill\""), 1),
            "type_unsupported"
        );
        assert_eq!(
            code(
                valid().replace("entrypoint = \"bin/echo\"", "entrypoint = \"../x\""),
                1
            ),
            "manifest_invalid_field"
        );
        assert_eq!(
            code(valid().replace("[\"dev\", \"test\"]", "[]"), 1),
            "manifest_invalid_field"
        );
        assert_eq!(code("= = =".into(), 1), "manifest_syntax");
        assert_eq!(
            code("x".repeat(MAX_MANIFEST_BYTES + 1), 1),
            "manifest_too_large"
        );
    }
}
