# T22 agent 3 (chat, attach): every edit to a test file

No test was deleted, added or loosened. Two causes only:

- A constant that held Vietnamese text (`PROVIDER_NO`, `PROVIDER_MAYBE`, `UNKNOWN`, `UNSUPPORTED`,
  `WAIT_UPLOAD`, `KEY_HINT`, `FIXTURE_NOTE`) now holds its catalog KEY, because the code keeps it in
  state (the error line, a red card, a failed load) and says it with `t(..)` when it draws. A test that
  compares what is DRAWN with the constant now compares with `crate::i18n::t(CONST)` (the same words in
  Vietnamese, which is the language every test runs in). Tests that compare what is STORED or RETURNED
  (`add_paths() == Err(TOO_MANY_FILES)`, `reason_off()`, `reason_waiting()`, `composer_error ==
  Some(UNSUPPORTED)`) are unchanged: they compare keys with keys.
- State that held a Vietnamese sentence now holds a key (`Load::Failed`, `Chat::composer_error`), so a
  test that read the sentence out of state reads it through `t(..)` / `composer_error_text()`.

Two of the edits keep a NEGATIVE assertion honest: with the constant a key, `!contains(CONST)` would
have passed for ever, so it is pointed at the drawn text (#3 `tests_composer.rs`, #4 `tests_t20.rs`).

| # | File | Test | Old assertion | New assertion | Why |
|---|------|------|---------------|---------------|-----|
| 1 | `apps/desktop/src/attach/tests.rs` | `a_stored_file_is_a_plain_card_and_the_provider_line_is_owed_once_while_it_never_said` | `AttachmentState::Error { reason: PROVIDER_NO.to_owned() }` | `reason: crate::i18n::t(PROVIDER_NO).to_owned()` | The chip's reason is drawn text (`Item::chip` says it with `t`); the constant is the key. |
| 2 | `apps/desktop/src/chat/tests.rs` | `t16c_fixture_chat_has_breadcrumb_header_and_unknown_status_bar` | `el.text == Some(super::view::FIXTURE_NOTE)` | `el.text == Some(crate::i18n::t(super::view::FIXTURE_NOTE))` | `FIXTURE_NOTE` is the key of the status bar's note; the bar draws `t(FIXTURE_NOTE)`. |
| 3 | `apps/desktop/src/chat/tests_composer.rs` | `lo12_bootstrap_lists_groups_and_an_empty_daemon_starts_from_group_moi` | `!h.texts().contains(super::view::FIXTURE_NOTE)` | `!h.texts().contains(crate::i18n::t(super::view::FIXTURE_NOTE))` | Same; a negative assertion that would be vacuous against a key. |
| 4 | `apps/desktop/src/chat/tests_t20.rs` | `t20_composer_is_taller_with_short_placeholder_and_accent_send` | `!any(e.text == Some(super::composer::KEY_HINT))` | `!any(e.text == Some(crate::i18n::t(super::composer::KEY_HINT)))` | `KEY_HINT` is the key of the keyboard help; a negative assertion that would be vacuous against a key. |
| 5 | `apps/desktop/src/chat/tests_attach.rs` | `the_paperclip_is_off_with_its_reason_until_the_daemon_has_answered_and_then_it_works` | `h.contains(UNKNOWN)` | `h.contains(crate::i18n::t(UNKNOWN))` | The paperclip's tooltip is drawn text; `UNKNOWN` is the key (rustfmt split the call over four lines). |
| 6 | `apps/desktop/src/chat/tests_attach.rs` | `a_daemon_that_predates_attachments_gets_no_file_and_no_id` | `h.contains(UNSUPPORTED)` | `h.contains(crate::i18n::t(UNSUPPORTED))` | Same (tooltip). The `composer_error == Some(UNSUPPORTED)` assertion of this test is unchanged: it compares stored keys. |
| 7 | `apps/desktop/src/chat/tests_attach.rs` | `files_chosen_in_the_dialog_become_chips_that_go_up_and_gửi_waits_for_them` | `h.contains(WAIT_UPLOAD)` | `h.contains(crate::i18n::t(WAIT_UPLOAD))` | Gửi's tooltip is drawn text. |
| 8 | `apps/desktop/src/chat/tests_attach.rs` | `the_provider_line_shows_once_under_the_cards_until_the_provider_says_it_can` | `provider_note(&w).as_deref() == Some(PROVIDER_MAYBE)` | `== Some(crate::i18n::t(PROVIDER_MAYBE))` | The provider line is drawn text. |
| 9 | `apps/desktop/src/chat/tests_attach.rs` | `a_provider_that_says_nothing_about_attachments_is_unknown_not_a_yes` | `Some(PROVIDER_MAYBE)` | `Some(crate::i18n::t(PROVIDER_MAYBE))` | Same. |
| 10 | `apps/desktop/src/chat/tests_attach.rs` | `a_provider_that_said_it_takes_no_attachments_blocks_them` (two assertions) | `h.contains(PROVIDER_NO)` (paperclip tooltip, Gửi tooltip) | `h.contains(crate::i18n::t(PROVIDER_NO))` | Both tooltips are drawn text. |
| 11 | `apps/desktop/src/chat/tests_attach/cards.rs` | `the_provider_line_is_one_row_of_twelve_between_the_cards_and_the_field` | `e.text == Some(PROVIDER_MAYBE)` | `e.text == Some(crate::i18n::t(PROVIDER_MAYBE))` | The provider line is drawn text. |
| 12 | `apps/desktop/src/chat/tests_live_daemon.rs` | `t18_real_daemon_takes_a_file_and_a_pasted_image` (`#[ignore]`, needs a daemon; it compiles in every run) | `.eq([Some(crate::attach::PROVIDER_MAYBE)])` | `.eq([Some(crate::i18n::t(crate::attach::PROVIDER_MAYBE))])` | The element's label is drawn text. Not run here (ignored); the edit is the same as #8. |
| 13 | `apps/desktop/src/workspace/tests_screens.rs` | `the_feed_and_the_thread_composers_share_one_toolbar` | `h.contains(crate::attach::UNKNOWN)` | `h.contains(crate::i18n::t(crate::attach::UNKNOWN))` | The feed composer's paperclip tooltip is drawn text. (A workspace test file, listed because it reads an attach constant.) |
| 14 | `apps/desktop/src/chat/tests_feed.rs` | `an_old_daemon_that_does_not_know_group_list_is_said_clearly_not_as_runtime_down` | `Load::Failed(text) if text.contains("cập nhật runtime")` | `... if crate::i18n::t(text).contains("cập nhật runtime")` | `Load::Failed` keeps the sentence's key (`chat.live.old_daemon`), not the sentence. |
| 15 | `apps/desktop/src/chat/tests_feed.rs` | `a_roots_list_without_its_echo_is_an_old_daemon_and_the_feed_says_so` | `Some(Load::Failed(text)) if text.contains("cập nhật runtime")` | `... if crate::i18n::t(text).contains("cập nhật runtime")` | Same. |
| 16 | `apps/desktop/src/chat/tests_feed.rs` | `the_three_invalid_request_sentences_of_contract_10_get_their_own_vietnamese_text` | `Some(Load::Failed(text)) if text.contains("từ chối cách mở danh sách")` | `... if crate::i18n::t(text).contains("từ chối cách mở danh sách")` | Same (`chat.live.list_refused`). |
| 17 | `apps/desktop/src/chat/tests_t13.rs` | `t13_only_a_safe_end_sends_and_every_refusal_says_why` (three assertions: "chưa được gửi", "đã đổi", "Chưa kết nối") | `chat.composer_error.as_deref().is_some_and(\|e\| e.contains(..))` | `chat.composer_error_text().is_some_and(\|e\| e.contains(..))` | `composer_error` keeps the refusal's key (`Cow::Borrowed`); `composer_error_text()` is what the composer draws (the key said in the current language). The words asserted are unchanged. |
