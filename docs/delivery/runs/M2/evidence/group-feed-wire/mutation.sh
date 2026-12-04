#!/usr/bin/env bash
# Mutation check for the group feed contract (break-task.md, contract 10).
# Each mutant changes one line, runs the tests that must notice, and restores the file.
# Run from the repository root on a clean tree: it refuses otherwise. Offline, no credentials.
set -u
cd "$(dirname "$0")/../../../../../.."
export CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never
if [ -z "${MUTATION_DRY:-}" ] && [ -n "$(git status --porcelain)" ]; then echo "tree is not clean: commit or stash first"; exit 2; fi

LIMIT="${MUTATION_LIMIT_S:-300}"   # a mutant that hangs a test is killed by the clock, and counts as killed
# Runs a command in its own process group, so a timeout also reaches the test binary cargo started.
limited() {
  python3 - "$LIMIT" "$@" <<'PY'
import os, signal, subprocess, sys
limit, cmd = int(sys.argv[1]), sys.argv[2:]
p = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, start_new_session=True)
try:
    out, _ = p.communicate(timeout=limit)
    sys.stdout.write(out)
    sys.exit(p.returncode)
except subprocess.TimeoutExpired:
    os.killpg(p.pid, signal.SIGKILL)
    p.communicate()
    sys.stdout.write(f"TIMEOUT after {limit}s (the test hung)\n")
    sys.exit(124)
PY
}

killed=0; survived=0
mutant() { # name file n-edits old1 new1 [old2 new2 ...] test-command...
  local name="$1" file="$2" n="$3"; shift 3
  local edits=("${@:1:$((2 * n))}"); shift $((2 * n))
  if ! python3 - "$file" "${edits[@]}" <<'PY'
import os, sys
path, edits = sys.argv[1], sys.argv[2:]
text = open(path).read()
for old, new in zip(edits[::2], edits[1::2]):
    if text.count(old) != 1:
        sys.exit(f"pattern found {text.count(old)} times in {path}: {old!r}")
    text = text.replace(old, new)
if not os.environ.get("MUTATION_DRY"):
    open(path, "w").write(text)
PY
  then echo "ERROR    $name (pattern)"; [ -n "${MUTATION_DRY:-}" ] || git checkout -q -- "$file"; survived=$((survived + 1)); return; fi
  if [ -n "${MUTATION_DRY:-}" ]; then echo "pattern ok: $name"; return; fi   # MUTATION_DRY=1: only check the patterns
  local out rc
  out=$(limited "$@" 2>&1); rc=$?
  git checkout -q -- "$file"
  if [ "$rc" -ne 0 ]; then
    killed=$((killed + 1))
    echo "KILLED   $name -> $(printf '%s\n' "$out" | rg -m1 -e '^test .* FAILED' -e 'panicked at' -e 'TIMEOUT' -e '^error' | cut -c1-150)"
  else
    survived=$((survived + 1)); echo "SURVIVED $name"
  fi
}

ST=crates/storage/src/lib.rs
T=(cargo test --locked -p emza-storage --test feed)
mutant "storage: group cursor uses < ... <= on activity (repeats the cursor group)" $ST 1 \
  "OR activity < ?1 OR (activity = ?1 AND id > ?2))" "OR activity <= ?1 OR (activity = ?1 AND id > ?2))" "${T[@]}"
mutant "storage: group cursor uses id >= on a tie" $ST 1 \
  "(activity = ?1 AND id > ?2))" "(activity = ?1 AND id >= ?2))" "${T[@]}"
mutant "storage: groups page in a different tie order than they are returned" $ST 1 \
  "ORDER BY activity DESC, id LIMIT ?4) p" "ORDER BY activity DESC, id DESC LIMIT ?4) p" "${T[@]}"
mutant "storage: a group's activity is its oldest thread, not its newest" $ST 1 \
  "(SELECT MAX(t.last_activity_ms) FROM thread t" "(SELECT MIN(t.last_activity_ms) FROM thread t" "${T[@]}"
mutant "storage: thread_count counts children too" $ST 1 \
  "WHERE t.group_id = p.id AND t.parent_id IS NULL)," "WHERE t.group_id = p.id)," "${T[@]}"
mutant "storage: a group cursor naming no group is accepted" $ST 1 \
  '"SELECT 1 FROM grp WHERE id = ?1 AND project_id = ?2",
                    params![cursor.id.as_str(), project.as_str()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(sql)?;
            if known.is_none() {' '"SELECT 1 FROM grp WHERE id = ?1 AND project_id = ?2",
                    params![cursor.id.as_str(), project.as_str()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(sql)?;
            if false {' "${T[@]}"
mutant "storage: the feed is oldest first" $ST 1 \
  "ORDER BY t.created_ms DESC, t.id DESC LIMIT ?5" "ORDER BY t.created_ms ASC, t.id ASC LIMIT ?5" "${T[@]}"
mutant "storage: the feed breaks a tie by id ascending" $ST 1 \
  "ORDER BY t.created_ms DESC, t.id DESC LIMIT ?5" "ORDER BY t.created_ms DESC, t.id ASC LIMIT ?5" "${T[@]}"
mutant "storage: the feed cursor repeats its own card" $ST 1 \
  "(t.created_ms, t.id) < (?3, ?4)" "(t.created_ms, t.id) <= (?3, ?4)" "${T[@]}"
mutant "storage: the roots feed includes children" $ST 1 \
  '"t.group_id = ?2 AND t.parent_id IS NULL"' '"t.group_id = ?2"' "${T[@]}"
mutant "storage: a child may be the parent of a feed" $ST 1 \
  "Some((parent_group, true))" "Some((parent_group, _))" "${T[@]}"
mutant "storage: a group given with the parent is not checked" $ST 1 \
  "group.as_ref().is_none_or(|g| g.as_str() == parent_group)" "true" "${T[@]}"
mutant "storage: a feed cursor with the wrong creation time is accepted" $ST 1 \
  "if created != Some(cursor.created_ms) {" "if created.is_none() {" "${T[@]}"
mutant "storage: the card shows the oldest run state, not the newest" $ST 1 \
  "ORDER BY r.created_ms DESC, r.id DESC LIMIT 1)
           FROM thread t" "ORDER BY r.created_ms ASC, r.id ASC LIMIT 1)
           FROM thread t" "${T[@]}"
mutant "storage: the card shows no children" $ST 1 \
  "(SELECT COUNT(*) FROM thread c WHERE c.parent_id = t.id)," "(SELECT 0)," "${T[@]}"

SV=crates/transport/src/server.rs
TT=(cargo test --locked -p emza-transport)
mutant "transport: a parent_id is accepted by the flat list" $SV 1 \
  "(ThreadListKind::All, _, None) => None," "(ThreadListKind::All, _, _) => None," "${TT[@]}"
mutant "transport: a feed is answered without list_kind" $SV 1 \
  "(self.backend.thread_feed(scope, before, cap)?, Some(kind))" "(self.backend.thread_feed(scope, before, cap)?, None)" "${TT[@]}"
mutant "transport: a feed has the flat list's default limit" $SV 1 \
  ".unwrap_or(THREAD_FEED_DEFAULT_LIMIT)" ".unwrap_or(THREAD_LIST_DEFAULT_LIMIT)" "${TT[@]}"
mutant "transport: group.list has half its default limit" $SV 1 \
  ".unwrap_or(GROUP_LIST_DEFAULT_LIMIT)" ".unwrap_or(GROUP_LIST_DEFAULT_LIMIT / 2)" "${TT[@]}"
mutant "transport: a malformed group command reads as an unknown one" crates/transport/src/wire.rs 1 \
  'bad("malformed group command")' 'bad(UNKNOWN_COMMAND_TYPE)' "${TT[@]}"
mutant "transport: a backend that serves nothing says something else than an older daemon" crates/transport/src/backend.rs 1 \
  "message: emza_protocol::UNKNOWN_COMMAND_TYPE.to_owned()," 'message: "not served".to_owned(),' "${TT[@]}"

SW=apps/server/src/wiring/worker.rs
TS=(cargo test --locked -p emza-server feed)
mutant "server: a title (group, thread) is stored as given, not in NFC" $SW 1 \
  "let title: String = title.nfc().collect();
    (!title.trim()" "let title: String = title.to_owned();
    (!title.trim()" "${TS[@]}"
mutant "server: a refused title gets its own sentence" $SW 1 \
  'failure("invalid_request", INVALID_GROUP_TITLE, false)' 'failure("invalid_request", "bad title", false)' "${TS[@]}"
mutant "server: a wrong scope is told as a wrong cursor" $SW 1 \
  '"E_INVALID_SCOPE" => invalid_list_request(),' '"E_INVALID_SCOPE" => failure("invalid_request", INVALID_CURSOR, false),' "${TS[@]}"
mutant "server: a card shows runs as children" $SW 1 \
  "child_count: Some(card.child_count)," "child_count: Some(card.run_count)," "${TS[@]}"
mutant "server: a group shows its creation as its activity" $SW 1 \
  "last_activity_at: format_utc(group.last_activity_ms)," "last_activity_at: format_utc(group.created_ms)," "${TS[@]}"
mutant "server: a feed cursor in another spelling (+5, 007) is read" apps/server/src/wiring/feed_cursor.rs 1 \
  "(ms_value.to_string() == ms).then_some((ms_value, id))" "Some((ms_value, id))" "${TS[@]}"

TC=(cargo test --locked -p emza-client)
CL=crates/client/src/lib.rs
mutant "client: any invalid_request to a group call becomes unsupported" $CL 1 \
  "if code == error_code::INVALID_REQUEST && message == UNKNOWN_COMMAND_TYPE => {" "if code == error_code::INVALID_REQUEST => {" "${TC[@]}"
mutant "client: an ack without the list_kind echo is believed" $CL 1 \
  "&& result.list_kind != Some(asked)" "&& false" "${TC[@]}"
mutant "client: requests in flight survive a dropped link" $CL 1 \
  "        self.vetting.commands.clear();
        self.vetting.list_kinds.clear();
        self.vetting.scopes.clear();" "" "${TC[@]}"
mutant "client: list_child_threads forgets the parent" $CL 1 \
  "            kind: Some(kind),
            parent_id: parent_id.map(str::to_owned)," "            kind: Some(kind),
            parent_id: None," "${TC[@]}"
mutant "client: the group pager has no page bound" crates/client/src/thread_pager.rs 1 \
  "if self.pages >= MAX_LIST_PAGES {" "if false {" "${TC[@]}"

PC=crates/protocol/src/control.rs
TP=(cargo test --locked -p emza-protocol)
mutant "protocol: created_at is serialized even when absent" $PC 1 \
  '#[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,' '#[serde(default)]
    pub created_at: Option<String>,' "${TP[@]}"
mutant "protocol: latest_thread_title is serialized even when absent" $PC 1 \
  '#[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_thread_title: Option<String>,' '#[serde(default)]
    pub latest_thread_title: Option<String>,' "${TP[@]}"
mutant "protocol: kind is serialized even when absent" $PC 1 \
  '#[serde(default, skip_serializing_if = "Option::is_none")]
        kind: Option<ThreadListKind>,' '#[serde(default)]
        kind: Option<ThreadListKind>,' "${TP[@]}"
mutant "protocol: list_kind is serialized even when absent" $PC 1 \
  '#[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_kind: Option<ThreadListKind>,' '#[serde(default)]
    pub list_kind: Option<ThreadListKind>,' "${TP[@]}"
mutant "protocol: an unknown kind is a decode error, not Unknown" $PC 1 \
  "    Children,
    #[serde(other)]
    Unknown," "    Children,
    Unknown," "${TP[@]}"

echo "== killed=$killed survived=$survived"
[ -z "${MUTATION_DRY:-}" ] && { [ -z "$(git status --porcelain)" ] || { echo "tree is dirty after the run"; exit 1; }; }
[ "$survived" -eq 0 ]
