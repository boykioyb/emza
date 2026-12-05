//! `account.*` and `leader.*` in the daemon (M3-T11, ADR-0031/0032): storage-backed account
//! references and the solo Leader, joined to the wire DTOs. Credentials never enter this module.

use std::fs::{self, DirBuilder};
use std::os::unix::fs::DirBuilderExt;
use std::time::Duration;

use emza_application::account::{
    Account, AccountAudit, AccountMode as StoreAccountMode, AccountModel as StoreAccountModel,
    AccountRepository, AccountStatus as StoreAccountStatus, NewAccount,
};
use emza_application::leader::{BotFields, LeaderRepository, PrimaryLeader, SoloLeaderUpsert};
use emza_application::ports::Support;
use emza_application::provider::{Login, ProviderSession, StartOptions};
use emza_application::session::{NewRunSnapshot, SessionRepository};
use emza_domain::ids::ProjectId;
use emza_plugin_host::PluginHost;
use emza_protocol::{
    AccountCommand, AccountMode, AccountModel, AccountModelPage, AccountPage, AccountResult,
    AccountStatus, AccountSummary, ErrorBody, LeaderAnswer, LeaderBot, LeaderCommand, LeaderResult,
    LeaderSummary, account_error, leader_error,
};
use emza_runtime::RunClock;

use super::{Wiring, failure, random_id, settings::correlation, spawn_provider};

const PROBE_WAIT: Duration = Duration::from_secs(5);

/// Everything run admission needs after Leader resolution.
pub(super) struct RunPlacement {
    pub(super) snapshot: Option<NewRunSnapshot>,
    pub(super) key: super::SessionKey,
    pub(super) account: Option<Account>,
    pub(super) options: StartOptions,
}

fn refusal(code: &str, message: &str, retryable: bool) -> ErrorBody {
    failure(code, message, retryable)
}

fn invalid_account() -> ErrorBody {
    refusal(account_error::INVALID, "invalid account request", false)
}

fn account_port_error(error: emza_application::ports::PortError) -> ErrorBody {
    match error.code {
        "E_INVALID_INPUT" => invalid_account(),
        "E_NOT_FOUND" => refusal(account_error::NOT_FOUND, "account not found", false),
        "E_STALE_VERSION" => refusal(
            account_error::CONFLICT,
            "account changed meanwhile, read it again",
            true,
        ),
        "E_ACCOUNT_IN_USE" => refusal(account_error::IN_USE, "account is still in use", false),
        _ => refusal(account_error::UNAVAILABLE, "accounts are unavailable", true),
    }
}

fn invalid_leader() -> ErrorBody {
    refusal(leader_error::INVALID, "invalid leader request", false)
}

fn leader_port_error(error: emza_application::ports::PortError) -> ErrorBody {
    match error.code {
        "E_INVALID_INPUT" => invalid_leader(),
        "E_NOT_FOUND" => refusal(
            leader_error::NOT_FOUND,
            "leader or project not found",
            false,
        ),
        "E_STALE_VERSION" => refusal(
            leader_error::CONFLICT,
            "leader changed meanwhile, read it again",
            true,
        ),
        _ => refusal(
            leader_error::UNAVAILABLE,
            "leader service is unavailable",
            true,
        ),
    }
}

fn account_dto(account: Account) -> AccountSummary {
    AccountSummary {
        id: account.id,
        provider: account.provider,
        label: account.label,
        mode: match account.mode {
            StoreAccountMode::Subscription => AccountMode::Subscription,
            StoreAccountMode::ApiKey => AccountMode::ApiKey,
        },
        status: match account.status {
            StoreAccountStatus::Unknown => AccountStatus::Unknown,
            StoreAccountStatus::Ready => AccountStatus::Ready,
            StoreAccountStatus::AuthRequired => AccountStatus::AuthRequired,
            StoreAccountStatus::Error => AccountStatus::Error,
        },
        status_checked_ms: account.status_checked_ms,
        version: account.version,
    }
}

fn model_dto(model: StoreAccountModel) -> AccountModel {
    AccountModel {
        model_id: model.model_id,
        source: model.source,
        fetched_ms: model.fetched_ms,
        entitlement: model.entitlement,
        billing_note: model.billing_note,
    }
}

fn leader_dto(project_id: &str, primary: Option<PrimaryLeader>) -> LeaderAnswer {
    LeaderAnswer {
        project_id: project_id.to_owned(),
        leader: primary.map(|primary| LeaderSummary {
            membership_id: primary.membership.id,
            account_id: primary.membership.account_id,
            role: primary.membership.role,
            created_ms: primary.membership.created_ms,
            bot: LeaderBot {
                id: primary.bot.id,
                name: primary.bot.fields.name,
                provider: primary.bot.fields.provider,
                default_model: primary.bot.fields.default_model,
                avatar_key: primary.bot.fields.avatar_key,
                version: primary.bot.version,
            },
        }),
    }
}

fn now_ms() -> i64 {
    super::UtcClock.now().at_ms
}

fn create_profile_dirs(data_root: &std::path::Path, id: &str) -> Result<(), ErrorBody> {
    let unavailable = || {
        refusal(
            account_error::UNAVAILABLE,
            "account profile cannot be prepared",
            true,
        )
    };
    let accounts = data_root.join("accounts");
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&accounts)
        .map_err(|_| unavailable())?;
    let profile = accounts.join(id);
    DirBuilder::new()
        .mode(0o700)
        .create(&profile)
        .map_err(|_| unavailable())?;
    for sub in ["config", "home"] {
        if let Err(_error) = DirBuilder::new().mode(0o700).create(profile.join(sub)) {
            let _ = fs::remove_dir_all(&profile);
            return Err(unavailable());
        }
    }
    Ok(())
}

impl Wiring {
    /// Seeds the development/test solo Leader of the default project. Only a provider whose
    /// manifest explicitly needs no account may be seeded; production accounts are never invented.
    pub(super) fn seed_dev_leader(&mut self) -> Result<(), ErrorBody> {
        if !self.dev_test_channel || self.provider_needs_account {
            return Ok(());
        }
        let project =
            ProjectId::parse(emza_storage::DEFAULT_PROJECT_ID).map_err(|_| invalid_leader())?;
        if self
            .repository()
            .primary_leader(&project)
            .map_err(leader_port_error)?
            .is_some()
        {
            return Ok(());
        }
        let random = || {
            random_id().map_err(|_| {
                refusal(
                    leader_error::UNAVAILABLE,
                    "leader service is unavailable",
                    true,
                )
            })
        };
        let upsert = SoloLeaderUpsert {
            project,
            bot_definition_id: format!("bot-{}", random()?),
            membership_id: format!("mem-{}", random()?),
            fields: BotFields {
                name: self.provider_name.clone(),
                provider: self.provider_name.clone(),
                default_model: None,
                avatar_key: Some("seed".to_owned()),
            },
            account_id: None,
            expected_bot_version: None,
        };
        self.repository_mut()
            .put_solo_leader(&upsert)
            .map_err(leader_port_error)?;
        Ok(())
    }

    /// Resolves the Leader a run of `thread` would use and turns it into the immutable snapshot
    /// written with the run. No provider process is spawned here; until M3-T07's pool exists, a
    /// provider that needs an account is fail-closed rather than run in the wrong environment.
    pub(super) fn run_snapshot_for_thread(
        &self,
        thread: &emza_domain::ids::ThreadId,
    ) -> Result<Option<NewRunSnapshot>, ErrorBody> {
        let Some(project) = self
            .repository()
            .project_of_thread(thread)
            .map_err(leader_port_error)?
        else {
            return Ok(None);
        };
        let primary = self
            .repository()
            .primary_leader(&project)
            .map_err(leader_port_error)?
            .ok_or_else(|| refusal(leader_error::NO_LEADER, "choose a Leader first", false))?;
        if primary.bot.fields.provider != self.provider_name {
            return Err(refusal(
                leader_error::UNAVAILABLE,
                "leader provider is unavailable",
                true,
            ));
        }
        if self.provider_needs_account && primary.membership.account_id.is_none() {
            return Err(refusal(
                leader_error::ACCOUNT_REQUIRED,
                "choose an account first",
                false,
            ));
        }
        Ok(Some(NewRunSnapshot {
            package_id: self.provider_package_id.clone(),
            package_version: self.provider_package_version.clone(),
            account_id: primary.membership.account_id.clone(),
            model_id: primary.bot.fields.default_model.clone(),
            bot_name: primary.bot.fields.name.clone(),
            membership_id: Some(primary.membership.id.clone()),
        }))
    }

    /// The session key and account profile a run of `thread` needs. The key never leaves the worker.
    pub(super) fn run_placement(
        &self,
        thread: &emza_domain::ids::ThreadId,
    ) -> Result<RunPlacement, ErrorBody> {
        let snapshot = self.run_snapshot_for_thread(thread)?;
        let account_id = snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.account_id.clone());
        let account = match &account_id {
            Some(id) => Some(
                self.repository()
                    .get_account(id)
                    .map_err(account_port_error)?
                    .ok_or_else(|| refusal(account_error::NOT_FOUND, "account not found", false))?,
            ),
            None => None,
        };
        let membership_id = snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.membership_id.clone());
        let resume = match &membership_id {
            Some(membership) => self
                .repository()
                .native_session(thread, membership)
                .map_err(|_| {
                    refusal(
                        leader_error::UNAVAILABLE,
                        "leader session store is unavailable",
                        true,
                    )
                })?
                .map(|session| session.native_session),
            None => None,
        };
        let options = StartOptions {
            model: snapshot
                .as_ref()
                .and_then(|snapshot| snapshot.model_id.clone()),
            resume,
        };
        let key = super::SessionKey {
            package_id: snapshot
                .as_ref()
                .map(|snapshot| snapshot.package_id.clone())
                .unwrap_or_else(|| self.provider_package_id.clone()),
            account_id,
        };
        Ok(RunPlacement {
            snapshot,
            key,
            account,
            options,
        })
    }

    fn probe_account(&self, account: &Account) -> Result<PluginHost, ErrorBody> {
        if account.provider != self.provider_name {
            return Err(refusal(
                account_error::UNAVAILABLE,
                "provider account service is unavailable",
                true,
            ));
        }
        let mut spec = self.provider_spec.clone();
        spec.data_root = Some(self.data_root.clone());
        let config = self.data_root.join(&account.profile_ref).join("config");
        spec.account_env = vec![
            ("CLAUDE_CONFIG_DIR".to_owned(), config.clone()),
            ("CODEX_HOME".to_owned(), config),
        ];
        spawn_provider(&spec, &self.provider_name).map_err(|_| {
            refusal(
                account_error::UNAVAILABLE,
                "provider account service is unavailable",
                true,
            )
        })
    }

    /// One `account.*` command. `actor` is the connection principal and only reaches audit rows.
    pub(super) fn account(
        &mut self,
        actor: &str,
        command: &AccountCommand,
    ) -> Result<AccountResult, ErrorBody> {
        match command {
            AccountCommand::List { after, limit, .. } => {
                let page = self
                    .repository()
                    .list_accounts(after.as_deref(), limit.unwrap_or(20))
                    .map_err(account_port_error)?;
                Ok(AccountResult::Page(AccountPage {
                    items: page.items.into_iter().map(account_dto).collect(),
                    next_after: page.next_after_id,
                }))
            }
            AccountCommand::Create {
                request_id,
                provider,
                label,
                mode,
            } => {
                if *mode != AccountMode::Subscription {
                    return Err(invalid_account());
                }
                let id = format!(
                    "acct-{}",
                    random_id().map_err(|_| {
                        refusal(account_error::UNAVAILABLE, "accounts are unavailable", true)
                    })?
                );
                create_profile_dirs(&self.data_root, &id)?;
                let new = NewAccount {
                    id: id.clone(),
                    provider: provider.clone(),
                    label: label.clone(),
                    mode: StoreAccountMode::Subscription,
                    profile_ref: format!("accounts/{id}"),
                };
                let audit = AccountAudit {
                    actor: actor.to_owned(),
                    correlation_id: correlation(request_id),
                };
                let created =
                    self.repository_mut()
                        .create_account(&new, &audit)
                        .map_err(|error| {
                            let _ = fs::remove_dir_all(self.data_root.join("accounts").join(&id));
                            account_port_error(error)
                        })?;
                Ok(AccountResult::One(account_dto(created)))
            }
            AccountCommand::Check { account_id, .. } => {
                let account = self
                    .repository()
                    .get_account(account_id)
                    .map_err(account_port_error)?
                    .ok_or_else(|| refusal(account_error::NOT_FOUND, "account not found", false))?;
                let mut probe = self.probe_account(&account)?;
                let report = probe.read_account(PROBE_WAIT).map_err(|_| {
                    refusal(
                        account_error::UNAVAILABLE,
                        "provider account service is unavailable",
                        true,
                    )
                })?;
                let status = if report.login == Login::LoggedOut
                    || report.error == Some("auth_required")
                {
                    StoreAccountStatus::AuthRequired
                } else if report.support == Support::Supported && report.login == Login::LoggedIn {
                    StoreAccountStatus::Ready
                } else if report.error.is_some() {
                    StoreAccountStatus::Error
                } else {
                    StoreAccountStatus::Unknown
                };
                let checked_ms = now_ms();
                let updated = self
                    .repository_mut()
                    .set_account_status(account_id, account.version, status, checked_ms)
                    .map_err(account_port_error)?;
                Ok(AccountResult::One(account_dto(updated)))
            }
            AccountCommand::Remove {
                request_id,
                account_id,
                expected_version,
            } => {
                let audit = AccountAudit {
                    actor: actor.to_owned(),
                    correlation_id: correlation(request_id),
                };
                self.repository_mut()
                    .remove_account(account_id, *expected_version, &audit)
                    .map_err(account_port_error)?;
                Ok(AccountResult::Removed(account_id.clone()))
            }
            AccountCommand::Models {
                account_id,
                refresh,
                after,
                limit,
                ..
            } => {
                if *refresh {
                    let account = self
                        .repository()
                        .get_account(account_id)
                        .map_err(account_port_error)?
                        .ok_or_else(|| {
                            refusal(account_error::NOT_FOUND, "account not found", false)
                        })?;
                    let mut probe = self.probe_account(&account)?;
                    let report = probe.list_models(PROBE_WAIT).map_err(|_| {
                        refusal(
                            account_error::UNAVAILABLE,
                            "provider model service is unavailable",
                            true,
                        )
                    })?;
                    if report.support != Support::Supported || report.error.is_some() {
                        return Err(refusal(
                            account_error::UNAVAILABLE,
                            "provider model service is unavailable",
                            false,
                        ));
                    }
                    let fetched_ms = report
                        .fetched_at_ms
                        .and_then(|ms| i64::try_from(ms).ok())
                        .unwrap_or_else(now_ms);
                    let source = report.source.unwrap_or_else(|| "provider".to_owned());
                    let models: Vec<StoreAccountModel> = report
                        .models
                        .into_iter()
                        .map(|model| StoreAccountModel {
                            account_id: account_id.clone(),
                            model_id: model.id,
                            source: source.clone(),
                            fetched_ms,
                            entitlement: model.entitlement.unwrap_or_else(|| "unknown".to_owned()),
                            billing_note: model.cost_note,
                        })
                        .collect();
                    self.repository_mut()
                        .replace_models(account_id, &models)
                        .map_err(account_port_error)?;
                }
                let page = self
                    .repository()
                    .list_models(account_id, after.as_deref(), limit.unwrap_or(50))
                    .map_err(account_port_error)?;
                Ok(AccountResult::Models(AccountModelPage {
                    account_id: account_id.clone(),
                    refreshed: *refresh,
                    items: page.items.into_iter().map(model_dto).collect(),
                    next_after: page.next_after_model_id,
                }))
            }
        }
    }

    /// One `leader.*` command. The write is one storage transaction; the wire actor currently has
    /// no audit table of its own for leader edits.
    pub(super) fn leader(
        &mut self,
        _actor: &str,
        command: &LeaderCommand,
    ) -> Result<LeaderResult, ErrorBody> {
        match command {
            LeaderCommand::Get { project_id, .. } => {
                let project = ProjectId::parse(project_id).map_err(|_| invalid_leader())?;
                if !self
                    .repository()
                    .project_exists(&project)
                    .map_err(leader_port_error)?
                {
                    return Err(refusal(
                        leader_error::NOT_FOUND,
                        "leader or project not found",
                        false,
                    ));
                }
                let primary = self
                    .repository()
                    .primary_leader(&project)
                    .map_err(leader_port_error)?;
                Ok(LeaderResult::State(leader_dto(project_id, primary)))
            }
            LeaderCommand::Set {
                project_id,
                name,
                provider,
                account_id,
                default_model,
                avatar_key,
                expected_bot_version,
                ..
            } => {
                let project = ProjectId::parse(project_id).map_err(|_| invalid_leader())?;
                if provider != &self.provider_name {
                    return Err(refusal(
                        leader_error::UNAVAILABLE,
                        "leader provider is unavailable",
                        true,
                    ));
                }
                if self.provider_needs_account && account_id.is_none() {
                    return Err(refusal(
                        leader_error::ACCOUNT_REQUIRED,
                        "choose an account first",
                        false,
                    ));
                }
                if let Some(account) = account_id {
                    let exists = self
                        .repository()
                        .get_account(account)
                        .map_err(account_port_error)?
                        .is_some();
                    if !exists {
                        return Err(refusal(
                            leader_error::NOT_FOUND,
                            "leader or project not found",
                            false,
                        ));
                    }
                }
                let random = || {
                    random_id().map_err(|_| {
                        refusal(
                            leader_error::UNAVAILABLE,
                            "leader service is unavailable",
                            true,
                        )
                    })
                };
                let upsert = SoloLeaderUpsert {
                    project,
                    bot_definition_id: format!("bot-{}", random()?),
                    membership_id: format!("mem-{}", random()?),
                    fields: BotFields {
                        name: name.clone(),
                        provider: provider.clone(),
                        default_model: default_model.clone(),
                        avatar_key: avatar_key.clone(),
                    },
                    account_id: account_id.clone(),
                    expected_bot_version: *expected_bot_version,
                };
                let primary = self
                    .repository_mut()
                    .put_solo_leader(&upsert)
                    .map_err(leader_port_error)?;
                Ok(LeaderResult::State(leader_dto(project_id, Some(primary))))
            }
        }
    }
}
