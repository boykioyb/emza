#!/usr/bin/env bash
# Mutation check for the project contract (break-task.md, contract 11).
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
  if [ "$rc" -ne 0 ] && printf '%s\n' "$out" | rg -q 'could not compile' \
     && ! printf '%s\n' "$out" | rg -q -e '^test .* FAILED' -e 'panicked at'; then
    # A mutant that does not build was not caught by any test: it counts against, not for.
    survived=$((survived + 1)); echo "NOT-A-KILL $name -> does not compile: $(printf '%s\n' "$out" | rg -m1 -e '^error' | cut -c1-150)"
  elif [ "$rc" -ne 0 ]; then
    killed=$((killed + 1))
    echo "KILLED   $name -> $(printf '%s\n' "$out" | rg -m1 -e '^test .* FAILED' -e 'panicked at' -e 'TIMEOUT' -e '^error' | cut -c1-150)"
  else
    survived=$((survived + 1)); echo "SURVIVED $name"
  fi
}

MG=crates/storage/src/migrations.rs
T=(cargo test --locked -p emza-storage)
mutant "runner: foreign keys are not switched off for a rebuilding step" $MG 1 \
  '    if rebuilds_tables {
        c.pragma_update(None, "foreign_keys", "OFF")?;
    }' '    if rebuilds_tables {}' "${T[@]}"
mutant "runner: foreign keys stay off after a rebuilding step" $MG 1 \
  'let restored = c.pragma_update(None, "foreign_keys", "ON");' 'let restored: Result<(), rusqlite::Error> = Ok(());' "${T[@]}"
mutant "runner: the foreign key check before the commit is skipped" $MG 1 \
  "if violations > 0 {" "if false {" "${T[@]}"
mutant "migration v4: grp.project_id is nullable" $MG 1 \
  "project_id TEXT NOT NULL REFERENCES project(id)" "project_id TEXT REFERENCES project(id)" "${T[@]}"
mutant "migration v4: an empty database's default project is dated 1, not left for the clock" $MG 1 \
  "COALESCE((SELECT MIN(created_ms) FROM grp), 0) AS created" "COALESCE((SELECT MIN(created_ms) FROM grp), 1) AS created" "${T[@]}"
mutant "migration v4: rolling back leaves the project table" $MG 1 \
  "DROP INDEX project_by_activity;
DROP TABLE project;" "DROP INDEX project_by_activity;" "${T[@]}"

mutant "migration v4: no partial index for the roots feed" $MG 1 \
  "CREATE INDEX thread_roots_by_created ON thread(group_id, created_ms DESC, id DESC)
    WHERE parent_id IS NULL;" "-- no index for the roots feed" "${T[@]}"
mutant "migration v4: no partial index for the children feed" $MG 1 \
  "CREATE INDEX thread_children_by_created ON thread(parent_id, created_ms DESC, id DESC)
    WHERE parent_id IS NOT NULL;" "-- no index for the children feed" "${T[@]}"

ST=crates/storage/src/lib.rs
mutant "storage: the page after a cursor is the OR form again (reads every page it skips)" $ST 1 \
  'Paging::After => ("AND (t.created_ms, t.id) < (?3, ?4)", FEED_ORDER),' 'Paging::After => ("AND (?3 IS NULL OR (t.created_ms, t.id) < (?3, ?4))", FEED_ORDER),' "${T[@]}"
mutant "storage: the stamp of the default project repeats on every open" $ST 1 \
  "WHERE id = ?1 AND created_ms = 0" "WHERE id = ?1" "${T[@]}"
mutant "storage: a thread write does not move its project" $ST 1 \
  "UPDATE project SET last_activity_ms = max(last_activity_ms, ?2)
          WHERE id = (SELECT g.project_id" "UPDATE project SET last_activity_ms = last_activity_ms
          WHERE id = (SELECT g.project_id" "${T[@]}"
mutant "storage: a new group does not move its project" $ST 1 \
  '"UPDATE project SET last_activity_ms = max(last_activity_ms, ?2) WHERE id = ?1"' '"UPDATE project SET last_activity_ms = last_activity_ms WHERE id = ?1 AND ?2 = ?2"' "${T[@]}"
mutant "storage: a new root thread does not move its project" $ST 1 \
  "// A new thread is activity of its project, in the same transaction (contract 11).
        touch_thread(&tx, thread, now)?;" "// A new thread is activity of its project, in the same transaction (contract 11).
        let _ = now;" "${T[@]}"
mutant "storage: the groups of every project are listed in each" $ST 1 \
  "AND (?5 IS NULL OR g.project_id = ?5)" "AND (?5 IS NULL OR 1 = 1)" "${T[@]}"
mutant "storage: a group cursor of another project is accepted" $ST 1 \
  '"SELECT 1 FROM grp WHERE id = ?1 AND project_id = ?2"' '"SELECT 1 FROM grp WHERE id = ?1 AND ?2 = ?2"' "${T[@]}"
mutant "storage: a project that does not exist is listed as empty" $ST 1 \
  "self.check_project(project)?;" "" "${T[@]}"
mutant "storage: a group in an unknown project is a different error" $ST 1 \
  '{
                err("E_INVALID_PROJECT", "invalid project", false)' '{
                err("E_NOT_FOUND", "parent record not found", false)' "${T[@]}"
mutant "storage: projects break a tie by id descending" $ST 1 \
  "ORDER BY p.last_activity_ms DESC, p.id LIMIT ?4" "ORDER BY p.last_activity_ms DESC, p.id DESC LIMIT ?4" "${T[@]}"
mutant "storage: the project cursor repeats its own project" $ST 1 \
  "(?1 IS NULL OR p.last_activity_ms < ?1" "(?1 IS NULL OR p.last_activity_ms <= ?1" "${T[@]}"
mutant "storage: a project cursor naming no project is accepted" $ST 1 \
  '"SELECT 1 FROM project WHERE id = ?1",
                    [cursor.id.as_str()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(sql)?;
            if known.is_none() {' '"SELECT 1 FROM project WHERE id = ?1",
                    [cursor.id.as_str()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(sql)?;
            if false {' "${T[@]}"
mutant "storage: every project counts every group" $ST 1 \
  "(SELECT COUNT(*) FROM grp g WHERE g.project_id = p.id)" "(SELECT COUNT(*) FROM grp g)" "${T[@]}"

SV=crates/transport/src/server.rs
TT=(cargo test --locked -p emza-transport)
mutant "transport: group.list is answered without the project echo" $SV 1 \
  "project_id: served.clone()," "project_id: None," "${TT[@]}"
mutant "transport: group.create is answered without the project echo" $SV 1 \
  "project_id: made.project_id," "project_id: None," "${TT[@]}"
mutant "transport: project.list has half its default limit" $SV 1 \
  ".unwrap_or(PROJECT_LIST_DEFAULT_LIMIT)" ".unwrap_or(PROJECT_LIST_DEFAULT_LIMIT / 2)" "${TT[@]}"
mutant "transport: a malformed project command reads as an unknown one" crates/transport/src/wire.rs 1 \
  'bad("malformed project command")' 'bad(UNKNOWN_COMMAND_TYPE)' "${TT[@]}"

SW=apps/server/src/wiring/worker.rs
TS=(cargo test --locked -p emza-server projects)
mutant "server: a title (project, group, thread) is stored as given, not in NFC" $SW 1 \
  "let title: String = title.nfc().collect();
    (!title.trim()" "let title: String = title.to_owned();
    (!title.trim()" "${TS[@]}"
mutant "server: a group in an unknown project gets the title's sentence" $SW 1 \
  '.create_group_in(&project, &group, &title)
                .map_err(|error| match error.code {
                    "E_INVALID_PROJECT" => invalid_project(),' '.create_group_in(&project, &group, &title)
                .map_err(|error| match error.code {
                    "E_INVALID_PROJECT" => failure("invalid_request", INVALID_GROUP_TITLE, false),' "${TS[@]}"
mutant "server: a malformed project on group.list gets the other sentence" $SW 1 \
  "project_or_default(project_id).map_err(|_| invalid_list_request())?;" "project_or_default(project_id).map_err(|_| invalid_project())?;" "${TS[@]}"
mutant "server: project ids look like thread ids" $SW 1 \
  'format!("p-{}"' 'format!("q-{}"' "${TS[@]}"
mutant "server: the group list does not say which project it served" $SW 1 \
  "                more: page.more,
                project_id: Some(project.to_string())," "                more: page.more,
                project_id: None," "${TS[@]}"
mutant "server: the group create does not say which project it used" $SW 1 \
  "                    group: group_dto(group),
                    project_id: Some(project.to_string())," "                    group: group_dto(group),
                    project_id: None," "${TS[@]}"

TC=(cargo test --locked -p emza-client)
CL=crates/client/src/lib.rs
mutant "client: an ack that names another project is believed" $CL 1 \
  "if result.project_id.as_deref() != Some(asked.as_str()) {" "if false {" "${TC[@]}"
mutant "client: list_groups_in forgets the project" $CL 1 \
  "            limit,
            project_id: project_id.map(str::to_owned)," "            limit,
            project_id: None," "${TC[@]}"
mutant "client: requests that named a project survive a dropped link" $CL 1 \
  "        self.vetting.list_kinds.clear();
        self.vetting.scopes.clear();" "        self.vetting.list_kinds.clear();" "${TC[@]}"

PC=crates/protocol/src/control.rs
TP=(cargo test --locked -p emza-protocol)
mutant "protocol: group.list serializes an absent project_id" $PC 1 \
  '        limit: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        project_id: Option<String>,' '        limit: Option<u32>,
        #[serde(default)]
        project_id: Option<String>,' "${TP[@]}"
mutant "protocol: the ack serializes an absent project_id" $PC 1 \
  'made the group in no project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,' 'made the group in no project.
    #[serde(default)]
    pub project_id: Option<String>,' "${TP[@]}"
mutant "protocol: the ack serializes absent projects" $PC 1 \
  '#[serde(default, skip_serializing_if = "Option::is_none")]
    pub projects: Option<Vec<ProjectSummary>>,' '#[serde(default)]
    pub projects: Option<Vec<ProjectSummary>>,' "${TP[@]}"

# ---- project.rename (added to contract 11) -----------------------------------------------------
mutant "rename, storage: a rename moves the project's activity" $ST 1 \
  '"UPDATE project SET title = ?2 WHERE id = ?1"' '"UPDATE project SET title = ?2, last_activity_ms = last_activity_ms + 1 WHERE id = ?1"' "${T[@]}"
mutant "rename, storage: the title is not checked" $ST 1 \
  '        check_title(title)?;
        let count = self' '        let count = self' "${T[@]}"
mutant "rename, storage: the title is checked before the project" $ST 1 \
  "if !self.has_project(project.as_str())? {" "if false {" "${T[@]}"
mutant "rename, storage: an unknown project is a different error" $ST 1 \
  'let invalid = || err("E_INVALID_PROJECT", "invalid project", false);' 'let invalid = || err("E_NOT_FOUND", "project not found", false);' "${T[@]}"
mutant "rename, transport: the ack carries no project" $SV 1 \
  '.project_rename(&project_id, &title)
                .map(|project| AckResult {
                    project: Some(project),' '.project_rename(&project_id, &title)
                .map(|project| AckResult {
                    project: None,' "${TT[@]}"
mutant "rename, transport: a malformed project.rename reads as an unknown command" crates/transport/src/wire.rs 1 \
  '"project.list" | "project.create" | "project.rename" => {' '"project.list" | "project.create" => {' "${TT[@]}"
mutant "rename, transport: the id and the title are swapped" $SV 1 \
  '.project_rename(&project_id, &title)' '.project_rename(&title, &project_id)' "${TT[@]}"
mutant "rename, server: the title is stored as given (no NFC, no check)" $SW 1 \
  'let title = clean_title(&title)' 'let title = Some(title.clone())' "${TS[@]}"
mutant "rename, server: an unknown project gets the title's sentence" $SW 1 \
  '.project_summary(&project)
                .map_err(|error| match error.code {
                    "E_NOT_FOUND" => invalid_project(),' '.project_summary(&project)
                .map_err(|error| match error.code {
                    "E_NOT_FOUND" => failure("invalid_request", INVALID_PROJECT_TITLE, false),' "${TS[@]}"
mutant "rename, server: the title is checked before the project" $SW 1 \
  '            wiring
                .service
                .repository()
                .project_summary(&project)
                .map_err(|error| match error.code {
                    "E_NOT_FOUND" => invalid_project(),
                    _ => wire_error(error),
                })?;
            let title = clean_title(&title)' '            let title = clean_title(&title)' "${TS[@]}"
mutant "rename, server: an id that is not an id gets the identifier sentence" $SW 1 \
  'ProjectId::parse(project_id).map_err(|_| invalid_project())?;
        let title = title.to_owned();' 'ProjectId::parse(project_id).map_err(invalid_id)?;
        let title = title.to_owned();' "${TS[@]}"
mutant "rename, client: an old daemon is not told apart from a refusal" $CL 1 \
  '(rid.clone(), "the daemon cannot rename projects"),' '(rid.clone(), "the daemon does not support projects"),' "${TC[@]}"
mutant "rename, client: the id and the title are swapped" $CL 1 \
  '            project_id: project_id.to_owned(),
            title: title.to_owned(),
        })?;
        Self::remember(
            &mut self.vetting.commands,
            (rid.clone(), "the daemon cannot rename projects"),' '            project_id: title.to_owned(),
            title: project_id.to_owned(),
        })?;
        Self::remember(
            &mut self.vetting.commands,
            (rid.clone(), "the daemon cannot rename projects"),' "${TC[@]}"
mutant "rename, protocol: the command has another name on the wire" $PC 1 \
  '#[serde(rename = "project.rename")]' '#[serde(rename = "project.rename2")]' "${TP[@]}"

# ---- a database from a newer version of Emza (schema v4 is one way) -----------------------------
NEWER=(cargo test --locked -p emza-server a_database_from_a_newer)
WG=apps/server/src/wiring.rs
mutant "newer db: the open error is passed through the table again (internal error)" $WG 1 \
  '"E_SCHEMA_NEWER" => failure(SCHEMA_NEWER, SCHEMA_NEWER_MESSAGE, false),' '"E_SCHEMA_NEWER" => wire_error(error),' "${NEWER[@]}"
mutant "newer db: the sentence loses its way out" $WG 1 \
  '; run that version, or restore a copy of the database made before it. The database was left untouched.' '. The database was left untouched.' "${NEWER[@]}"
mutant "newer db: the sentence says nothing about the file" $WG 1 \
  ' The database was left untouched."' '"' "${NEWER[@]}"
mutant "newer db: the daemon exits 70 as for any start failure" $SW 1 \
  '"provider_failed" | super::SCHEMA_NEWER => 78,' '"provider_failed" => 78,' "${NEWER[@]}"

echo "== killed=$killed survived=$survived"
[ -z "${MUTATION_DRY:-}" ] && { [ -z "$(git status --porcelain)" ] || { echo "tree is dirty after the run"; exit 1; }; }
[ "$survived" -eq 0 ]
