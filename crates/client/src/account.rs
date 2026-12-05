//! Calls of `account.*` (M3-T20): list/create/check/remove account references and read model
//! discovery snapshots. Credentials and profile paths are never arguments or results.

use crate::oneshot::{self, CallError};
use emza_protocol::{
    AccountCommand, AccountMode, AccountModelPage, AccountPage, AccountSummary, ErrorBody,
};
use std::io::ErrorKind;
use std::path::Path;
use std::time::Duration;

const REQUEST_ID: &str = "account-call";

/// Why an account call did not bring its answer back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountError {
    /// Nobody accepts on the socket. Carries the I/O error kind, never a path.
    Unreachable(ErrorKind),
    /// The connection was made and nothing came back within the deadline.
    Timeout,
    /// The daemon closed the connection, sent an invalid frame, omitted the expected field, or did
    /// not echo the account id this call asked about.
    Protocol,
    /// A daemon that predates `account.*` ("unknown command type").
    Unsupported,
    /// The daemon answered with a typed error.
    Refused(ErrorBody),
}

fn map(error: CallError) -> AccountError {
    match error {
        CallError::Unreachable(kind) => AccountError::Unreachable(kind),
        CallError::Timeout => AccountError::Timeout,
        CallError::Protocol => AccountError::Protocol,
        CallError::Unsupported => AccountError::Unsupported,
        CallError::Refused(body) => AccountError::Refused(body),
    }
}

/// `account.list`: one page ordered by account id.
pub fn account_list(
    socket: &Path,
    timeout: Duration,
    after: Option<&str>,
    limit: Option<u32>,
) -> Result<AccountPage, AccountError> {
    oneshot::call(
        socket,
        timeout,
        REQUEST_ID,
        serde_json::to_vec(&AccountCommand::List {
            request_id: REQUEST_ID.to_owned(),
            after: after.map(str::to_owned),
            limit,
        }),
        |ack| ack.accounts,
    )
    .map_err(map)
}

/// `account.create`: creates a subscription account reference. M3 does not accept API keys here.
pub fn account_create(
    socket: &Path,
    timeout: Duration,
    provider: &str,
    label: &str,
) -> Result<AccountSummary, AccountError> {
    oneshot::call(
        socket,
        timeout,
        REQUEST_ID,
        serde_json::to_vec(&AccountCommand::Create {
            request_id: REQUEST_ID.to_owned(),
            provider: provider.to_owned(),
            label: label.to_owned(),
            mode: AccountMode::Subscription,
        }),
        |ack| ack.account,
    )
    .map_err(map)
}

/// `account.check`: asks the provider to check sign-in state again.
pub fn account_check(
    socket: &Path,
    timeout: Duration,
    account_id: &str,
) -> Result<AccountSummary, AccountError> {
    oneshot::call(
        socket,
        timeout,
        REQUEST_ID,
        serde_json::to_vec(&AccountCommand::Check {
            request_id: REQUEST_ID.to_owned(),
            account_id: account_id.to_owned(),
        }),
        |ack| ack.account,
    )
    .map_err(map)
}

/// `account.remove`: removes the account record, never its profile directory.
pub fn account_remove(
    socket: &Path,
    timeout: Duration,
    account_id: &str,
    expected_version: u64,
) -> Result<String, AccountError> {
    oneshot::call(
        socket,
        timeout,
        REQUEST_ID,
        serde_json::to_vec(&AccountCommand::Remove {
            request_id: REQUEST_ID.to_owned(),
            account_id: account_id.to_owned(),
            expected_version,
        }),
        |ack| ack.account_removed,
    )
    .map_err(map)
}

/// `account.models`: one page of models. The answer must echo `account_id`; a missing or wrong echo
/// is protocol failure, never a page for the wrong account.
pub fn account_models(
    socket: &Path,
    timeout: Duration,
    account_id: &str,
    refresh: bool,
    after: Option<&str>,
    limit: Option<u32>,
) -> Result<AccountModelPage, AccountError> {
    oneshot::call(
        socket,
        timeout,
        REQUEST_ID,
        serde_json::to_vec(&AccountCommand::Models {
            request_id: REQUEST_ID.to_owned(),
            account_id: account_id.to_owned(),
            refresh,
            after: after.map(str::to_owned),
            limit,
        }),
        |ack| {
            ack.account_models
                .filter(|page| page.account_id == account_id)
        },
    )
    .map_err(map)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oneshot::serve_once;

    #[test]
    fn account_models_requires_the_echo_of_the_same_account() {
        let good = serve_once(
            r#"{"type":"ack","request_id":"account-call","result":{"account_models":{"account_id":"a-1","refreshed":false,"items":[]}}}"#,
        );
        let page = account_models(&good, Duration::from_millis(500), "a-1", false, None, None)
            .expect("matching echo");
        assert!(page.items.is_empty() && !page.refreshed);
        let _ = std::fs::remove_file(good);

        let wrong = serve_once(
            r#"{"type":"ack","request_id":"account-call","result":{"account_models":{"account_id":"a-2","refreshed":false,"items":[]}}}"#,
        );
        assert_eq!(
            account_models(&wrong, Duration::from_millis(500), "a-1", false, None, None),
            Err(AccountError::Protocol)
        );
        let _ = std::fs::remove_file(wrong);
    }

    #[test]
    fn a_typed_refusal_is_returned_without_being_rewritten() {
        let socket = serve_once(
            r#"{"type":"error","request_id":"account-call","error":{"code":"account_in_use","message":"account is still in use","retryable":false}}"#,
        );
        match account_remove(&socket, Duration::from_millis(500), "a-1", 3) {
            Err(AccountError::Refused(error)) => assert_eq!(error.code, "account_in_use"),
            other => panic!("typed refusal expected, got {other:?}"),
        }
        let _ = std::fs::remove_file(socket);
    }
}
