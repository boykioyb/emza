#!/usr/bin/env bash
# Mutation check for the thread.list paging contract (break-task.md, contract 9).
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
T=(cargo test --locked -p emza-storage --test thread_page)
mutant "storage: cursor uses <= on activity (repeats the cursor row)" $ST 1 \
  "OR last_activity_ms < ?2" "OR last_activity_ms <= ?2" "${T[@]}"
mutant "storage: cursor uses id >= (repeats the cursor row on a tie)" $ST 1 \
  "OR ((parent_id IS NOT NULL) = ?3 AND id > ?4))))" "OR ((parent_id IS NOT NULL) = ?3 AND id >= ?4))))" "${T[@]}"
mutant "storage: cursor compares the kind the wrong way" $ST 1 \
  "AND ((parent_id IS NOT NULL) > ?3" "AND ((parent_id IS NOT NULL) < ?3" "${T[@]}"
mutant "storage: a child sorts before its parent on a tie" $ST 1 \
  "ORDER BY last_activity_ms DESC, (parent_id IS NOT NULL), id" "ORDER BY last_activity_ms DESC, (parent_id IS NULL), id" "${T[@]}"
mutant "storage: a cursor naming no thread is accepted" $ST 1 \
  "if kind != Some(i64::from(cursor.is_child)) {" "if false {" "${T[@]}"
mutant "storage: more is true on an exactly full last page" $ST 1 \
  "let more = threads.len() > limit as usize;" "let more = threads.len() >= limit as usize;" "${T[@]}"

TR=crates/transport/src/server/paging.rs   # was server/thread_list.rs until contract 10 made the fit generic
TT=(cargo test --locked -p emza-transport)
# The budget has two independent guards (the prefix sum and the final check of the real frame
# length): removing either alone changes nothing, because the other still trims. Both together:
mutant "transport: the frame budget is not applied (both guards removed)" $TR 2 \
  "if used.saturating_add(size) > room {" "if false && used.saturating_add(size) > room {" \
  "if frame_len(request_id, &items, cursor, &ack) <= MAX_FRAME_BYTES {" "if true {" "${TT[@]}"
mutant "transport: a trimmed page carries no next_before" $TR 1 \
  "let mut continues = keep < total || more;" "let mut continues = more;" "${TT[@]}"
mutant "transport: the cursor is the first thread of the page, not the last" $TR 1 \
  "cursors[items.len() - 1].as_str()" "cursors[0].as_str()" "${TT[@]}"
mutant "transport: a limit of 0 reaches the backend" crates/transport/src/server.rs 1 \
  ".clamp(1, THREAD_LIST_MAX_LIMIT)" ".clamp(0, THREAD_LIST_MAX_LIMIT)" "${TT[@]}"
mutant "transport: no limit means a small page, not the old ceiling" crates/transport/src/server.rs 1 \
  ".unwrap_or(THREAD_LIST_DEFAULT_LIMIT)" ".unwrap_or(THREAD_LIST_DEFAULT_LIMIT / 2)" "${TT[@]}"

SC=apps/server/src/wiring/thread_cursor.rs
TS=(cargo test --locked -p emza-server thread)
mutant "server: a non-canonical activity (+5, 007) is accepted" $SC 1 \
  "if last_activity_ms.to_string() != ms {" "if false {" "${TS[@]}"
mutant "server: kind 1 decodes as a root" $SC 1 \
  '"1" => true,' '"1" => false,' "${TS[@]}"
mutant "server: an unreadable cursor gets its own sentence" apps/server/src/wiring/worker.rs 1 \
  "thread_cursor::decode(raw).ok_or_else(thread_cursor::invalid)" 'thread_cursor::decode(raw).ok_or_else(|| failure("invalid_request", "bad cursor", false))' "${TS[@]}"
mutant "server: a limit of 0 gives an empty page that claims more" apps/server/src/wiring/worker.rs 1 \
  "let limit = u32::try_from(limit.clamp(1, MAX_PAGE)).unwrap_or(1);
        self.0.call(move |wiring| {
            let page = wiring
                .service
                .repository()
                .list_local_thread_page(" "let limit = u32::try_from(limit.min(MAX_PAGE)).unwrap_or(1);
        self.0.call(move |wiring| {
            let page = wiring
                .service
                .repository()
                .list_local_thread_page(" "${TS[@]}"

TC=(cargo test --locked -p emza-client)
mutant "client: the pager follows a cursor it already used" crates/client/src/thread_pager.rs 1 \
  "|| !self.given.insert(next.clone())" "|| false" "${TC[@]}"
mutant "client: the pager has no page bound" crates/client/src/thread_pager.rs 1 \
  "if self.pages >= MAX_LIST_PAGES {" "if false {" "${TC[@]}"
mutant "client: list_threads_page forgets before" crates/client/src/lib.rs 1 \
  "            before: before.map(str::to_owned),
            limit,
            kind: None,
            parent_id: None,
        })
    }" "            before: None,
            limit,
            kind: None,
            parent_id: None,
        })
    }" "${TC[@]}"

TP=(cargo test --locked -p emza-protocol)
mutant "protocol: before is serialized even when absent" crates/protocol/src/control.rs 1 \
  '        #[serde(default, skip_serializing_if = "Option::is_none")]
        before: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limit: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kind' '        #[serde(default)]
        before: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limit: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kind' "${TP[@]}"
mutant "protocol: next_before is serialized even when absent" crates/protocol/src/control.rs 1 \
  'Opaque to the client.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_before: Option<String>,' 'Opaque to the client.
    #[serde(default)]
    pub next_before: Option<String>,' "${TP[@]}"

echo "== killed=$killed survived=$survived"
[ -z "${MUTATION_DRY:-}" ] && { [ -z "$(git status --porcelain)" ] || { echo "tree is dirty after the run"; exit 1; }; }
[ "$survived" -eq 0 ]
