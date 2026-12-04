use std::collections::BTreeSet;
use std::fs::{File, symlink_metadata};
use std::io::Read;
use std::path::{Component, Path};

use serde::Deserialize;

use crate::{Capability, Error};

const MAX_MANIFEST_BYTES: usize = 16 * 1024;
const MAX_MODULE_BYTES: usize = 64 * 1024;
const MAX_CONTRIBUTIONS: usize = 32;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Manifest {
    pub id: String,
    publisher: String,
    version: String,
    sdk: u32,
    entrypoint: String,
    #[serde(default)]
    pub permissions: Vec<Capability>,
    #[serde(default)]
    pub settings: Vec<Setting>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Setting {
    pub slot: i32,
    pub key: String,
    pub min: i32,
    pub max: i32,
    pub default: i32,
    pub apply_mode: ApplyMode,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ApplyMode {
    Instant,
    NextRequest,
}

impl Manifest {
    pub(crate) fn load(directory: &Path) -> Result<(Self, Vec<u8>), Error> {
        let input = read_file(&directory.join("emza.toml"), MAX_MANIFEST_BYTES)?;
        let manifest: Self = toml::from_slice(&input).map_err(|_| Error::InvalidManifest)?;
        manifest.validate()?;
        let module = read_file(&directory.join(&manifest.entrypoint), MAX_MODULE_BYTES)?;
        Ok((manifest, module))
    }

    fn validate(&self) -> Result<(), Error> {
        if self.sdk != 1 {
            return Err(Error::UnsupportedSdk);
        }
        let entrypoint = Path::new(&self.entrypoint);
        let mut parts = entrypoint.components();
        if self.id.len() > 96
            || !self.id.split('.').all(valid_label)
            || !valid_label(&self.publisher)
            || !self.id.rsplit_once('.').is_some_and(|(owner, _)| {
                owner
                    .rsplit_once('.')
                    .is_some_and(|(_, name)| name == self.publisher)
            })
            || semver::Version::parse(&self.version).is_err()
            || !matches!(parts.next(), Some(Component::Normal(_)))
            || parts.next().is_some()
            || !matches!(
                entrypoint.extension().and_then(|ext| ext.to_str()),
                Some("wasm" | "wat")
            )
            || self.permissions.len() > MAX_CONTRIBUTIONS
            || self.settings.len() > MAX_CONTRIBUTIONS
        {
            return Err(Error::InvalidManifest);
        }

        let mut permissions = BTreeSet::new();
        for permission in &self.permissions {
            if permission.tool <= 0
                || permission.resource <= 0
                || !valid_label(&permission.scope)
                || !permissions.insert(permission)
            {
                return Err(Error::InvalidManifest);
            }
        }

        let mut slots = BTreeSet::new();
        let mut keys = BTreeSet::new();
        for setting in &self.settings {
            if setting.slot <= 0
                || !valid_label(&setting.key)
                || setting.min < 0
                || !(setting.min..=setting.max).contains(&setting.default)
                || !slots.insert(setting.slot)
                || !keys.insert(&setting.key)
            {
                return Err(Error::InvalidManifest);
            }
        }
        Ok(())
    }
}

fn valid_label(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 32
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

// The operator supplies a stable local directory. Reject links and non-regular
// files in that directory. This loader is not an archive extractor.
fn read_file(path: &Path, max_bytes: usize) -> Result<Vec<u8>, Error> {
    if !symlink_metadata(path)
        .map_err(Error::ReadPackage)?
        .is_file()
    {
        return Err(Error::InvalidPackageFile);
    }
    let mut content = Vec::new();
    File::open(path)
        .map_err(Error::ReadPackage)?
        .take((max_bytes + 1) as u64)
        .read_to_end(&mut content)
        .map_err(Error::ReadPackage)?;
    if content.len() > max_bytes {
        return Err(Error::PackageFileTooLarge);
    }
    Ok(content)
}
