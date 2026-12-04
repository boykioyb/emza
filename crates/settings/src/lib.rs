//! Emza settings: declarations, validation and the pure resolver of ADR-0011.
//!
//! No IO, no async runtime, no wire format. Storage keeps values as opaque data; this crate is the only place
//! that knows what a valid declaration or a valid value is.

pub mod decl;
pub mod error;
pub mod json;
pub mod key;
pub mod registry;
pub mod resolve;
pub mod scope;
pub mod service;
pub mod value;

pub use decl::{ApplyMode, Merge, Sensitivity, SettingDecl, Sync};
pub use error::{DeclError, RegistryError, ResolveError, ValueError};
pub use json::{redacted_json, value_from_json, value_to_json};
pub use key::{PackageId, SettingKey};
pub use registry::Registry;
pub use resolve::{
    Effective, EffectiveSource, Layer, LayerOutcome, LayerReport, Lock, Reason, ResetHint, resolve,
    would_widen,
};
pub use scope::Scope;
pub use service::{ApplyStatus, Caller, Change, Denial, ServiceError, SettingsService};
pub use value::{SettingType, SettingValue, validate_value};
