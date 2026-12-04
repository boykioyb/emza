//! In-memory registry of validated declarations. Pure: the composition root fills it (core declarations, then the
//! declarations of installed packages, R2-44).

use std::collections::BTreeMap;

use crate::decl::SettingDecl;
use crate::error::{RegistryError, ResolveError};
use crate::key::SettingKey;
use crate::resolve::{Effective, Layer, resolve};

/// Declarations by key, in key order.
#[derive(Debug, Clone, Default)]
pub struct Registry {
    decls: BTreeMap<SettingKey, SettingDecl>,
}

impl Registry {
    /// An empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Validate and add a declaration.
    ///
    /// # Errors
    /// [`RegistryError::Decl`] for an invalid declaration, [`RegistryError::DuplicateKey`] when the key exists
    /// (the registry never overwrites; a package update re-registers after unregistering its namespace).
    pub fn register(&mut self, decl: SettingDecl) -> Result<(), RegistryError> {
        decl.validate().map_err(RegistryError::Decl)?;
        if self.decls.contains_key(&decl.key) {
            return Err(RegistryError::DuplicateKey);
        }
        self.decls.insert(decl.key.clone(), decl);
        Ok(())
    }

    /// Remove every declaration owned by `owner` (`<publisher>/<name>`); returns how many. Stored values are not
    /// touched here: they stay as orphans (plugin-conventions).
    pub fn unregister_namespace(&mut self, owner: &str) -> usize {
        let before = self.decls.len();
        self.decls.retain(|_, d| d.owner.as_str() != owner);
        before - self.decls.len()
    }

    /// Declaration of a key.
    pub fn get(&self, key: &SettingKey) -> Option<&SettingDecl> {
        self.decls.get(key)
    }

    /// All declarations in key order.
    pub fn iter(&self) -> impl Iterator<Item = &SettingDecl> {
        self.decls.values()
    }

    /// Number of declarations.
    pub fn len(&self) -> usize {
        self.decls.len()
    }

    /// True when nothing is registered.
    pub fn is_empty(&self) -> bool {
        self.decls.is_empty()
    }

    /// Resolve a registered key; `None` when the key is unknown.
    pub fn resolve(
        &self,
        key: &SettingKey,
        layers: &[Layer],
    ) -> Option<Result<Effective, ResolveError>> {
        self.get(key).map(|d| resolve(d, layers))
    }
}
