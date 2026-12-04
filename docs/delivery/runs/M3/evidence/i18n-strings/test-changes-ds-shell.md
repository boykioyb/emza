# T22 agent 1: test edits

One test edit (no test deleted, no assertion loosened):

- File: `crates/design-system/src/components/tests.rs`
- Test: `lo16_the_composer_toolbar_has_attach_an_optional_context_and_the_action_last`
- Old assertion: `.is_some_and(|h| h.contains(ATTACH_SOON))`
- New assertion: `.is_some_and(|h| h.contains(attach_soon()))`
- Reason: the public const `ATTACH_SOON` ("Chưa có trong bản này") became the function `attach_soon()` (the words now come from the catalog key `ds.composer.attach_soon`); the assertion is the same, the tooltip must still contain the words.

No other test was edited. Tests that read the converted words (for example `failed_run_never_shows_the_wire_message_or_an_unknown_code`, `t30_*` toast and banner tests, `s5_2_and_s5_3_*` in `slice_tests.rs`) are unchanged and pass in the default language (Vietnamese).
