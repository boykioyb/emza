#!/usr/bin/env bash
# Mutation check for attachments (break-task.md, contract 12) and the demo mock scenario (Lô 17.2).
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


# ---- protocol: the codec, the limits, what is not on the wire when it is empty ------------------
PC=crates/protocol/src/control.rs
PL=crates/protocol/src/lib.rs
PA=crates/protocol/src/attachment.rs
TP=(cargo test --locked -p emza-protocol)
mutant "protocol: a message may carry 24 attachments (a history page no longer fits)" $PA 1 \
  "pub const ATTACHMENT_MAX_PER_MESSAGE_CEILING: u32 = 16;" "pub const ATTACHMENT_MAX_PER_MESSAGE_CEILING: u32 = 24;" "${TP[@]}"
mutant "protocol: a chunk may be 48 KiB (the whole frame)" $PA 1 \
  "pub const ATTACHMENT_CHUNK_MAX_BYTES: usize = 32 * 1024;" "pub const ATTACHMENT_CHUNK_MAX_BYTES: usize = 48 * 1024;" "${TP[@]}"
mutant "protocol: upper case hex is a hash" $PA 1 \
  "matches!(b, b'0'..=b'9' | b'a'..=b'f')" "matches!(b, b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F')" "${TP[@]}"
mutant "protocol: unpadded base64 decodes" $PA 1 \
  "STANDARD.decode(data).ok()" "base64::engine::general_purpose::STANDARD_NO_PAD.decode(data).ok()" "${TP[@]}"
mutant "protocol: run.start serializes an empty attachment_ids" $PL 1 \
  '        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        attachment_ids: Vec<String>,' '        #[serde(default)]
        attachment_ids: Vec<String>,' "${TP[@]}"
mutant "protocol: a run without attachments serializes an empty list" $PC 1 \
  '    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<AttachmentSummary>,' '    #[serde(default)]
    pub attachments: Vec<AttachmentSummary>,' "${TP[@]}"
mutant "protocol: a provider that never said is serialized as null" $PL 1 \
  '    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<bool>,' '    #[serde(default)]
    pub attachments: Option<bool>,' "${TP[@]}"
mutant "protocol: the unattached echo is serialized when absent" $PC 1 \
  '    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<AttachmentSummary>>,' '    #[serde(default)]
    pub attachments: Option<Vec<AttachmentSummary>>,' "${TP[@]}"

# ---- transport ----------------------------------------------------------------------------------
SV=crates/transport/src/server.rs
WR=crates/transport/src/wire.rs
TT=(cargo test --locked -p emza-transport)
mutant "transport: an empty chunk reaches the backend" $SV 1 \
  "if !bytes.is_empty() && bytes.len() <= ATTACHMENT_CHUNK_MAX_BYTES =>" "if bytes.len() <= ATTACHMENT_CHUNK_MAX_BYTES =>" "${TT[@]}"
mutant "transport: a chunk of any length reaches the backend" $SV 1 \
  "if !bytes.is_empty() && bytes.len() <= ATTACHMENT_CHUNK_MAX_BYTES =>" "if !bytes.is_empty() =>" "${TT[@]}"
mutant "transport: run.start with attachments is started without them" $SV 1 \
  "}) if !attachment_ids.is_empty() => self" "}) if false => self" "${TT[@]}"
mutant "transport: a malformed attachment command reads as an unknown one" $WR 1 \
  'bad("malformed attachment command")' 'bad(UNKNOWN_COMMAND_TYPE)' "${TT[@]}"

# ---- client -------------------------------------------------------------------------------------
CL=crates/client/src/lib.rs
CA=crates/client/src/attachment.rs
CU=crates/client/src/uds.rs
TC=(cargo test --locked -p emza-client)
mutant "client: chunks are not charged to the budget" $CL 1 \
  "self.vetting.chunk_bytes += cost;" "let _ = cost;" "${TC[@]}"
mutant "client: the budget is never given back" $CL 1 \
  "                self.release_chunk(&request_id);" "                let _ = &request_id;" "${TC[@]}"
mutant "client: an ack that names other files is believed" $CL 1 \
  "if echoed.as_deref() != Some(asked.as_slice()) {" "if false {" "${TC[@]}"
mutant "client: a window of a thousand chunks" $CA 1 \
  "pub const UPLOAD_WINDOW: usize = 8;" "pub const UPLOAD_WINDOW: usize = 1000;" "${TC[@]}"
mutant "client: a file that is not the one sent is believed" $CA 1 \
  "stored.size == self.size() && self.final_hash.as_deref() == Some(stored.sha256.as_str())" "true" "${TC[@]}"
mutant "client: a dropped link is not noticed by the upload" $CA 1 \
  "client.link_drops() != self.link_drops" "false" "${TC[@]}"
mutant "client: the chunks are not hashed" $CA 1 \
  "                    self.hasher.update(bytes);" "                    let _ = bytes;" "${TC[@]}"
mutant "client: a failed upload does not let its session go" $CA 1 \
  "if matches!(self.phase, Phase::Failed(_)) && !self.abandoned {" "if false {" "${TC[@]}"
mutant "client: the socket buffer is the default" $CU 1 \
  "    let _ =
        nix::sys::socket::setsockopt(&s, nix::sys::socket::sockopt::SndBuf, &SOCKET_BUFFER_BYTES);" "" cargo test --locked -p emza-tests-harness --test attachments_uds

# ---- storage: the blob store --------------------------------------------------------------------
BL=crates/storage/src/blobs.rs
ST=crates/storage/src/lib.rs
MG=crates/storage/src/migrations.rs
TS=(cargo test --locked -p emza-storage)
mutant "blobs: a chunk at the wrong offset is taken" $BL 1 "if offset != open.received {" "if false {" "${TS[@]}"
mutant "blobs: a chunk past the declared size is taken" $BL 1 ".filter(|end| *end <= open.declared)" ".filter(|_| true)" "${TS[@]}"
mutant "blobs: a short upload can be finished" $BL 1 "if open.received != open.declared {" "if false {" "${TS[@]}"
mutant "blobs: a wrong hash is accepted" $BL 1 "if !is_sha256_hex(sha256) || actual != sha256 {" "if false {" "${TS[@]}"
mutant "blobs: the part file is copied, not renamed" $BL 1 \
  "fs::rename(&done.part, &target).map_err(io)?;" "fs::copy(&done.part, &target).map(|_| ()).map_err(io)?;" "${TS[@]}"
mutant "blobs: directories are readable by others" $BL 2 \
  "        .mode(0o700)" "        .mode(0o755)" \
  "fs::set_permissions(path, fs::Permissions::from_mode(0o700)).map_err(io)" "fs::set_permissions(path, fs::Permissions::from_mode(0o755)).map_err(io)" "${TS[@]}"
mutant "blobs: files are readable by others" $BL 1 "            .mode(0o600)" "            .mode(0o644)" "${TS[@]}"
mutant "blobs: an upload a dead daemon left is kept" $BL 1 "if fs::remove_file(entry.path()).is_ok() {" "if true {" "${TS[@]}"
mutant "blobs: a file of the wrong size is read" $BL 1 "if file.metadata().map_err(|_| not_found())?.len() != size {" "if false {" "${TS[@]}"
mutant "blobs: any number of uploads can be open" $BL 1 "if self.open.len() >= self.max_open {" "if false {" "${TS[@]}"
mutant "blobs: the sweep removes blobs that are in use" $BL 1 "if !in_use(sha256) && fs::remove_file(file.path()).is_ok() {" "if fs::remove_file(file.path()).is_ok() {" "${TS[@]}"
mutant "blobs: a cancelled upload keeps its part file" $BL 1 \
  "        if let Some(open) = self.open.remove(upload.as_str()) {
            let _ = fs::remove_file(&open.part);
        }" "        self.open.remove(upload.as_str());" "${TS[@]}"

# ---- storage: the rows --------------------------------------------------------------------------
mutant "storage: a run is made though a file cannot be attached" $ST 1 "if changed != 1 {" "if false {" "${TS[@]}"
mutant "storage: a file of any age can be attached" $ST 1 "WHERE id = ?3 AND run_id IS NULL AND created_ms >= ?4" "WHERE id = ?3 AND run_id IS NULL AND ?4 = ?4" "${TS[@]}"
mutant "storage: a file on a message can be attached again" $ST 1 "WHERE id = ?3 AND run_id IS NULL AND created_ms >= ?4" "WHERE id = ?3 AND created_ms >= ?4" "${TS[@]}"
mutant "storage: expiry takes the files that are on a message" $ST 1 \
  '"DELETE FROM attachment WHERE run_id IS NULL AND created_ms < ?1"' '"DELETE FROM attachment WHERE created_ms < ?1"' "${TS[@]}"
mutant "storage: the attachments of a message come in any order" $ST 1 "WHERE run_id = ?1 ORDER BY position" "WHERE run_id = ?1 ORDER BY id" "${TS[@]}"
mutant "schema v5: a file may be on a message without a place" $MG 1 \
  "    CHECK ((run_id IS NULL) = (position IS NULL))" "    CHECK (1)" "${TS[@]}"

# ---- runtime ------------------------------------------------------------------------------------
RS=crates/runtime/src/service.rs
TR=(cargo test --locked -p emza-runtime)
mutant "runtime: a provider that said no is given attachments" $RS 1 \
  "if self.provider.capabilities().attachments == Support::Unsupported {" "if false {" "${TR[@]}"
mutant "runtime: a run with attachments starts without a source" $RS 1 \
  "if self.attachment_source.is_none() {" "if false {" "${TR[@]}"
mutant "runtime: the provider is started the plain way, files and all" $RS 1 \
  "(Some(source), false) => self.provider.start_with_attachments(" "(Some(source), false) if false => self.provider.start_with_attachments(" "${TR[@]}"

# ---- plugin-host: bytes through the source, only for the message's files ------------------------
PH=crates/plugin-host/src/lib.rs
TH=(cargo test --locked -p emza-plugin-host --test mock_provider attachments)
mutant "host: a provider may read a file the message does not have" $PH 1 \
  "                let file = run
                    .attachments
                    .iter()
                    .find(|a| a.id == request.attachment_id)?;" "                let file = run.attachments.first()?;" "${TH[@]}"
mutant "host: one read is served per poll of the daemon" $PH 1 \
  "                        deadline = deadline
                            .max(Instant::now() + READ_FOLLOW_UP)
                            .min(started + wait.max(READ_BATCH_MAX));" "                        let _ = &mut deadline;" "${TH[@]}"
mutant "host: a provider may ask for a million bytes at once" $PH 1 \
  "let max = (request.len as usize).min(ATTACHMENT_READ_MAX_BYTES);" "let max = request.len as usize;" "${TH[@]}"
mutant "host: a provider that said no is sent the files anyway" $PH 1 \
  "if self.hello.capabilities.attachments == emza_sdk::Support::Unsupported {" "if false {" "${TH[@]}"

# ---- the mock reads what it is given ------------------------------------------------------------
ME=packages/providers/mock/src/engine.rs
MS=packages/providers/mock/src/scenario.rs
MD=packages/providers/mock/src/demo.rs
TM=(cargo test --locked -p emza-providers-mock)
mutant "mock: a file that is not the declared one is not reported" $ME 1 \
  "let verdict = if reading.offset == file.size && hash == file.sha256 {" "let verdict = if true {" "${TM[@]}"
mutant "mock: what it reads is not hashed" $ME 1 "            reading.hasher.update(&bytes);" "            let _ = &bytes;" "${TM[@]}"
mutant "mock: demo plays the same turn every time" $ME 1 "                    self.turns += 1;" "" "${TM[@]}"
mutant "mock: every scenario says it reads files" $MS 1 \
  "attachments: if self == Scenario::Demo {" "attachments: if true {" "${TM[@]}"
mutant "mock: demo has no end to its turns" $MD 1 "let index = turn % TURNS.len();" "let index = turn.min(TURNS.len() - 1);" "${TM[@]}"

# ---- the daemon ---------------------------------------------------------------------------------
WA=apps/server/src/wiring/attachments.rs
WI=apps/server/src/wiring.rs
WK=apps/server/src/wiring/worker.rs
TD=(cargo test --locked -p emza-server attachments)
mutant "daemon: a name keeps its bidi controls" $WA 1 \
  ".filter(|c| !c.is_control() && !is_invisible_format(*c))" ".filter(|c| !c.is_control())" "${TD[@]}"
mutant "daemon: a name keeps its path" $WA 1 \
  "let last = name.rsplit(['/', '\\\\']).next().unwrap_or(\"\");" "let last = name.as_str();" "${TD[@]}"
mutant "daemon: a file over the limit is opened" $WA 1 \
  "if size > self.attachments.config.max_bytes {" "if false {" "${TD[@]}"
mutant "daemon: a chunk over the limit is written" $WA 1 \
  "if data.len() > ATTACHMENT_CHUNK_MAX_BYTES {" "if false {" "${TD[@]}"
mutant "daemon: an id that is no id cannot be cancelled quietly" $WA 1 \
  "        if let Ok(upload) = UploadId::parse(upload_id) {
            self.attachments.blobs.cancel(&upload);
        }" "        let upload = UploadId::parse(upload_id).map_err(|_| refused(INVALID_UPLOAD))?;
        self.attachments.blobs.cancel(&upload);" "${TD[@]}"
mutant "daemon: files live in a directory every database shares" $WA 1 \
  '    root.push(".attachments");
    PathBuf::from(root)' '    drop(root);
    db.parent()
        .map_or_else(|| PathBuf::from("attachments"), |dir| dir.join("attachments"))' "${TD[@]}"
mutant "daemon: an unattached file never expires" $WA 1 \
  "i64::try_from(self.ttl.as_millis()).unwrap_or(i64::MAX)" "i64::MAX" "${TD[@]}"
mutant "daemon: a message may be given a hundred files" $WA 1 \
  "                u64::from(ATTACHMENT_MAX_PER_MESSAGE_CEILING)," "                100," "${TD[@]}"
mutant "daemon: an out-of-range limit is accepted" $WA 1 \
  ".filter(|value| (min..=max).contains(value))" ".filter(|_| true)" "${TD[@]}"
mutant "daemon: a malformed media type is kept" $WA 1 \
  "(name_ok(kind) && name_ok(subtype)).then(|| text.to_ascii_lowercase())" "Some(text.to_ascii_lowercase())" "${TD[@]}"
mutant "daemon: the start-up sweep does not run" $WI 1 "        wiring.sweep_at_start(abandoned);" "        let _ = abandoned;" "${TD[@]}"
mutant "daemon: an unknown provider capability is sent as no" $WI 1 \
  "Support::Unknown => None," "Support::Unknown => Some(false)," "${TD[@]}"
mutant "daemon: the history forgets the attachments" $WK 1 \
  "                    attachments: stored
                        .attachments
                        .into_iter()
                        .map(super::attachments::attachment_dto)
                        .collect()," "                    attachments: Vec::new()," "${TD[@]}"
mutant "daemon: a bad limit in the environment is a default" $WA 1 \
  '.ok_or_else(|| {
                    failure(
                        "invalid_request",
                        &format!("{name} must be a whole number from {min} to {max}"),
                        false,
                    )
                })' '.or(Some(None)).ok_or_else(|| {
                    failure("invalid_request", "never", false)
                })' "${TD[@]}"

echo "== killed=$killed survived=$survived"
[ -z "${MUTATION_DRY:-}" ] && { [ -z "$(git status --porcelain)" ] || { echo "tree is dirty after the run"; exit 1; }; }
[ "$survived" -eq 0 ]
