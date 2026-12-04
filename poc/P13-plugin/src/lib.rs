//! Disposable M1 host for a local WASM package with a two-function capability ABI.
#![forbid(unsafe_code)]

mod manifest;

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::SystemTime;

use manifest::{ApplyMode, Manifest};
use serde::Deserialize;
use wasmi::{
    Caller, Config, EnforcedLimits, Engine, ExternType, Instance, Linker, Module, Store,
    StoreLimits, StoreLimitsBuilder, TrapCode, ValType,
};

const ABI_MODULE: &str = "emza_v1";
const READ_TOOL: &str = "read_tool";
const READ_SETTING: &str = "read_setting";
const FUEL_PER_CALL: u64 = 10_000;
const MAX_AUDIT_PER_CALL: usize = 32;
pub const DENIED: i32 = -1;

#[derive(Debug)]
pub enum Error {
    ReadPackage(std::io::Error),
    InvalidPackageFile,
    PackageFileTooLarge,
    InvalidManifest,
    UnsupportedSdk,
    InvalidModule,
    ForbiddenImport,
    InvalidSetting,
    Instantiate,
    InvalidExport,
    Quarantined,
    GuestFailed(Option<TrapCode>),
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(deny_unknown_fields)]
pub struct Capability {
    pub tool: i32,
    pub resource: i32,
    pub scope: String,
}

/// Trusted, read-only fixture catalog. Guests supply numeric tool and resource IDs.
#[derive(Default)]
pub struct Gateway {
    values: BTreeMap<Capability, u32>,
}

impl Gateway {
    pub fn new(values: BTreeMap<Capability, u32>) -> Self {
        Self { values }
    }

    fn read(&self, plugin: &Plugin, target: &Capability) -> Option<i32> {
        if plugin.manifest.permissions.contains(target) && plugin.grants.borrow().contains(target) {
            return i32::try_from(*self.values.get(target)?).ok();
        }
        None
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Deny,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    Tool {
        tool: i32,
        resource: i32,
        decision: Decision,
    },
    GuestFailure {
        trap: Option<TrapCode>,
    },
}

#[derive(Debug)]
pub struct AuditRecord {
    pub at: SystemTime,
    pub event: Event,
}

/// One installed package. Settings and quarantine live for the lifetime of
/// this handle. Installation alone grants no host capability.
pub struct Plugin {
    manifest: Manifest,
    module: Module,
    values: BTreeMap<i32, Cell<i32>>,
    quarantined: Cell<bool>,
    grants: RefCell<BTreeSet<Capability>>,
}

impl Plugin {
    /// Load a package from an operator-selected stable local directory.
    /// Invalid manifests, modules and imports are rejected before registration.
    pub fn install(directory: &Path) -> Result<Self, Error> {
        let (manifest, bytes) = Manifest::load(directory)?;
        let mut config = Config::default();
        config
            .consume_fuel(true)
            .allow_start_fn(false)
            .enforced_limits(EnforcedLimits::strict())
            .set_max_recursion_depth(128);
        let module = Module::new(&Engine::new(&config), bytes).map_err(|_| Error::InvalidModule)?;
        if !module.imports().all(|import| {
            let params = match (import.module(), import.name()) {
                (ABI_MODULE, READ_TOOL) => &[ValType::I32, ValType::I32][..],
                (ABI_MODULE, READ_SETTING) => &[ValType::I32][..],
                _ => return false,
            };
            matches!(import.ty(), ExternType::Func(ty)
                if ty.params() == params && ty.results() == [ValType::I32])
        }) {
            return Err(Error::ForbiddenImport);
        }

        let values = manifest
            .settings
            .iter()
            .map(|setting| (setting.slot, Cell::new(setting.default)))
            .collect();
        Ok(Self {
            manifest,
            module,
            values,
            quarantined: Cell::new(false),
            grants: RefCell::default(),
        })
    }

    pub fn id(&self) -> &str {
        &self.manifest.id
    }

    pub fn registered_tools(&self) -> &[Capability] {
        &self.manifest.permissions
    }

    /// Grant a capability to this installation from trusted host policy.
    pub fn grant(&self, capability: Capability) {
        self.grants.borrow_mut().insert(capability);
    }

    /// Revoke a grant for future tool calls, including in existing requests.
    pub fn revoke(&self, capability: &Capability) {
        self.grants.borrow_mut().remove(capability);
    }

    /// Update this package's setting by its manifest key. Reject unknown
    /// keys and out-of-range values without changing effective settings.
    pub fn set(&self, key: &str, value: i32) -> Result<(), Error> {
        let setting = self
            .manifest
            .settings
            .iter()
            .find(|setting| setting.key == key && (setting.min..=setting.max).contains(&value))
            .ok_or(Error::InvalidSetting)?;
        self.values
            .get(&setting.slot)
            .ok_or(Error::InvalidSetting)?
            .set(value);
        Ok(())
    }

    /// Open a fresh guest instance. The host supplies the request identity,
    /// scope and gateway. Next-request settings are captured here.
    pub fn open_request<'a>(
        &'a self,
        request_id: u64,
        scope: &'a str,
        gateway: &'a Gateway,
    ) -> Result<Request<'a>, Error> {
        if self.quarantined.get() {
            return Err(Error::Quarantined);
        }

        let snapshot = self
            .values
            .iter()
            .map(|(&slot, value)| (slot, value.get()))
            .collect();
        let limits = StoreLimitsBuilder::new()
            .instances(1)
            .memories(1)
            .memory_size(256 * 1024)
            .tables(1)
            .table_elements(128)
            .build();
        let engine = self.module.engine();
        let mut store = Store::new(
            engine,
            Context {
                plugin: self,
                scope,
                gateway,
                snapshot,
                limits,
                audit: Vec::new(),
            },
        );
        store.limiter(|context| &mut context.limits);
        let mut linker = Linker::new(engine);
        linker
            .func_wrap(
                ABI_MODULE,
                READ_TOOL,
                |mut caller: Caller<'_, Context<'_>>, tool: i32, resource: i32| {
                    caller.data_mut().read_tool(tool, resource)
                },
            )
            .map_err(|_| Error::Instantiate)?;
        linker
            .func_wrap(
                ABI_MODULE,
                READ_SETTING,
                |caller: Caller<'_, Context<'_>>, slot: i32| caller.data().read_setting(slot),
            )
            .map_err(|_| Error::Instantiate)?;
        let instance = linker
            .instantiate_and_start(&mut store, &self.module)
            .map_err(|_| Error::Instantiate)?;
        Ok(Request {
            request_id,
            instance,
            store,
        })
    }
}

struct Context<'a> {
    plugin: &'a Plugin,
    scope: &'a str,
    gateway: &'a Gateway,
    snapshot: BTreeMap<i32, i32>,
    limits: StoreLimits,
    audit: Vec<AuditRecord>,
}

impl Context<'_> {
    fn read_tool(&mut self, tool: i32, resource: i32) -> Result<i32, wasmi::Error> {
        if self.audit.len() >= MAX_AUDIT_PER_CALL {
            return Err(wasmi::Error::new("audit limit"));
        }
        let target = Capability {
            tool,
            resource,
            scope: self.scope.to_owned(),
        };
        let value = self.gateway.read(self.plugin, &target);
        let decision = if value.is_some() {
            Decision::Allow
        } else {
            Decision::Deny
        };
        self.record(Event::Tool {
            tool,
            resource,
            decision,
        });
        Ok(value.unwrap_or(DENIED))
    }

    fn read_setting(&self, slot: i32) -> i32 {
        let setting = self
            .plugin
            .manifest
            .settings
            .iter()
            .find(|setting| setting.slot == slot);
        match setting.map(|setting| setting.apply_mode) {
            Some(ApplyMode::Instant) => self
                .plugin
                .values
                .get(&slot)
                .map(Cell::get)
                .unwrap_or(DENIED),
            Some(ApplyMode::NextRequest) => self.snapshot.get(&slot).copied().unwrap_or(DENIED),
            None => DENIED,
        }
    }

    fn record(&mut self, event: Event) {
        self.audit.push(AuditRecord {
            at: SystemTime::now(),
            event,
        });
    }
}

pub struct Request<'a> {
    request_id: u64,
    instance: Instance,
    store: Store<Context<'a>>,
}

impl Request<'_> {
    /// Invoke an export with the v1 signature. A guest trap quarantines the
    /// installation. Each invocation owns its fuel budget and audit output.
    pub fn invoke(&mut self, export: &str, args: (i32, i32)) -> Result<i32, Error> {
        self.store.data_mut().audit.clear();
        if self.store.data().plugin.quarantined.get() {
            return Err(Error::Quarantined);
        }

        let function = self
            .instance
            .get_typed_func::<(i32, i32), i32>(&self.store, export)
            .map_err(|_| Error::InvalidExport)?;
        self.store
            .set_fuel(FUEL_PER_CALL)
            .map_err(|_| Error::Instantiate)?;
        function.call(&mut self.store, args).map_err(|error| {
            let trap = error.as_trap_code();
            let context = self.store.data_mut();
            context.plugin.quarantined.set(true);
            context.record(Event::GuestFailure { trap });
            Error::GuestFailed(trap)
        })
    }

    pub fn audit(&self) -> (u64, &str, &str, &[AuditRecord]) {
        let context = self.store.data();
        (
            self.request_id,
            context.plugin.id(),
            context.scope,
            &context.audit,
        )
    }
}
