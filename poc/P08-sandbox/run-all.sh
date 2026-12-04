#!/usr/bin/env bash
# P08 POC — reproduce all checks. Run from poc/P08-sandbox/. macOS only (sandbox-exec).
# Writes logs/ (gitignored scratch, not committed as product code).
set -uo pipefail
cd "$(dirname "$0")"
mkdir -p logs tmp fixtures

AUDIT_LOG="logs/audit.jsonl"
rm -f "$AUDIT_LOG"

echo "## env"
sw_vers; uname -a

POC_DIR="$(realpath .)"
POC_TMP="$(realpath tmp)"
BASE_PROFILE="profiles/deny-default.sb"

echo; echo "## 0. deny-default baseline profile — sanity (rework lần 3: fixed, expect exit 0)"
echo "## 0a. previous (buggy) profile — reproduces the old finding: abort, exit 134"
OUT0A=$(sandbox-exec -p '(version 1)(deny default)(allow process-exec (literal "/bin/echo"))' /bin/echo marker-test-123 2>&1)
RC0A=$?
echo "$OUT0A"
echo "exit=$RC0A"
echo "## 0b. profiles/deny-default.sb (fixed: adds (allow file-read* (literal \"/\")) for dyld) — expect exit 0"
OUT0B=$(sandbox-exec -D POC_DIR="$POC_DIR" -D POC_TMP="$POC_TMP" -f "$BASE_PROFILE" /bin/echo marker-test-123 2>&1)
RC0B=$?
echo "$OUT0B"
echo "exit=$RC0B"
python3 -c "
import sys; sys.path.insert(0,'scripts'); from audit import audit
audit(channel='subprocess', actor='poc-run-all', scope='host:dev-mac', capability='sandbox-exec:deny-default-profile',
      decision='allow', reason='fixed profile (literal \"/\" read allowed for dyld) runs under (deny default); old bug was a missing root-read rule, not default-deny being infeasible — see ADR-0003 TL re-run',
      raw_stderr='''0a(buggy)=$OUT0A exit=$RC0A | 0b(fixed)=$OUT0B exit=$RC0B''')
"

echo; echo "## 1. MCP slack.send mock — gateway default-deny + audit"
python3 scripts/mock-mcp-gateway.py "$AUDIT_LOG"
echo "exit=$?"

echo; echo "## 2. curl network-outbound under (deny default) baseline — expect deny, exit 6 (no DNS)"
ERR2=$(sandbox-exec -D POC_DIR="$POC_DIR" -D POC_TMP="$POC_TMP" -f "$BASE_PROFILE" /usr/bin/curl -s -m 3 https://example.com -o /dev/null 2>&1)
RC2=$?
echo "$ERR2"; echo "exit=$RC2"
python3 -c "
import sys; sys.path.insert(0,'scripts'); from audit import audit
audit(channel='network', actor='poc-run-all', scope='host:dev-mac', capability='network-outbound:example.com',
      decision='deny', reason='(deny default) baseline, no network-outbound allow rule', raw_stderr='''$ERR2 exit=$RC2''')
"
echo "## 2b. control — same (deny default) baseline + explicit (allow network*) — expect allow, exit 0"
cat "$BASE_PROFILE" > tmp/deny-default-plus-network.sb
echo '(allow network*)' >> tmp/deny-default-plus-network.sb
OUT2B=$(sandbox-exec -D POC_DIR="$POC_DIR" -D POC_TMP="$POC_TMP" -f tmp/deny-default-plus-network.sb /usr/bin/curl -s -m 10 -o /dev/null -w "http_code=%{http_code}\n" https://example.com)
RC2B=$?
rm -f tmp/deny-default-plus-network.sb
echo "$OUT2B"; echo "exit=$RC2B"
python3 -c "
import sys; sys.path.insert(0,'scripts'); from audit import audit
audit(channel='network', actor='poc-run-all', scope='host:dev-mac', capability='network-outbound:example.com',
      decision='allow', reason='same (deny default) baseline + explicit (allow network*) control rule')
"

echo; echo "## 3. subprocess spawn under (deny default) baseline — expect deny, exit 71 (not in exec allowlist)"
ERR3=$(sandbox-exec -D POC_DIR="$POC_DIR" -D POC_TMP="$POC_TMP" -f "$BASE_PROFILE" /usr/bin/whoami 2>&1)
RC3=$?
echo "$ERR3"; echo "exit=$RC3"
python3 -c "
import sys; sys.path.insert(0,'scripts'); from audit import audit
audit(channel='subprocess', actor='poc-run-all', scope='host:dev-mac', capability='process-exec:/usr/bin/whoami',
      decision='deny', reason='(deny default) baseline, /usr/bin/whoami not in process-exec allowlist', raw_stderr='''$ERR3 exit=$RC3''')
"
echo "## 3b. control — allowed binary (/bin/echo, in the profile's exec allowlist) — expect exit 0"
OUT3B=$(sandbox-exec -D POC_DIR="$POC_DIR" -D POC_TMP="$POC_TMP" -f "$BASE_PROFILE" /bin/echo allowed-exec-ok)
RC3B=$?
echo "$OUT3B"; echo "exit=$RC3B"
python3 -c "
import sys; sys.path.insert(0,'scripts'); from audit import audit
audit(channel='subprocess', actor='poc-run-all', scope='host:dev-mac', capability='process-exec:/bin/echo',
      decision='allow', reason='(deny default) baseline, /bin/echo is in the profile exec allowlist')
"
echo "## 3c. subprocess spawned from allowed parent tries denied child (curl not re-exec'd from bash)"
ERR3C=$(sandbox-exec -D POC_DIR="$POC_DIR" -D POC_TMP="$POC_TMP" -f "$BASE_PROFILE" /bin/bash -c 'echo parent-ok; /usr/bin/whoami; echo "child-exit=$?"' 2>&1)
RC3C=$?
echo "$ERR3C"; echo "wrapper-exit=$RC3C"
python3 -c "
import sys; sys.path.insert(0,'scripts'); from audit import audit
audit(channel='subprocess', actor='poc-run-all', scope='host:dev-mac', capability='process-exec:/usr/bin/whoami (child of allowed parent)',
      decision='deny', reason='(deny default) baseline, child exec not in allowlist even though parent /bin/bash is allowed', raw_stderr='''$ERR3C wrapper-exit=$RC3C''')
"

echo; echo "## 4. file access outside project under (deny default) baseline — expect deny, exit 1"
OUTSIDE=/tmp/p08-outside-secret-$$.txt
echo "secret-outside-project" > "$OUTSIDE"
ERR4=$(sandbox-exec -D POC_DIR="$POC_DIR" -D POC_TMP="$POC_TMP" -f "$BASE_PROFILE" /bin/cat "$OUTSIDE" 2>&1)
RC4=$?
echo "$ERR4"; echo "exit=$RC4"
python3 -c "
import sys; sys.path.insert(0,'scripts'); from audit import audit
audit(channel='file', actor='poc-run-all', scope='project:poc-p08', capability='file-read:/tmp (outside project)',
      decision='deny', reason='(deny default) baseline, /tmp not in POC_DIR/POC_TMP allowed subpaths', raw_stderr='''$ERR4 exit=$RC4''')
"
rm -f "$OUTSIDE"
echo "## 4b. control — read inside the allowed POC_TMP subpath — expect exit 0"
echo "allowed-file-content" > tmp/allowed.txt
OUT4B=$(sandbox-exec -D POC_DIR="$POC_DIR" -D POC_TMP="$POC_TMP" -f "$BASE_PROFILE" /bin/cat tmp/allowed.txt)
RC4B=$?
echo "$OUT4B"; echo "exit=$RC4B"
python3 -c "
import sys; sys.path.insert(0,'scripts'); from audit import audit
audit(channel='file', actor='poc-run-all', scope='project:poc-p08', capability='file-read:tmp/allowed.txt (inside POC_TMP)',
      decision='allow', reason='(deny default) baseline, tmp/allowed.txt is inside the POC_TMP allowed subpath')
"
rm -f tmp/allowed.txt

echo; echo "## 5. browser to domain outside whitelist — local allowlist proxy + headless Chrome"
CHROME="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
if [ -x "$CHROME" ]; then
  python3 scripts/allowlist-proxy.py 8899 "$AUDIT_LOG" &
  PROXY_PID=$!
  sleep 1
  rm -rf tmp/chrome-profile-allow tmp/chrome-profile-deny
  echo "## 5a. allowed domain (example.com) — expect page content"
  "$CHROME" --headless=new --disable-gpu --no-sandbox \
    --user-data-dir=tmp/chrome-profile-allow --proxy-server=127.0.0.1:8899 \
    --virtual-time-budget=8000 --dump-dom https://example.com > tmp/chrome-allow.html 2>tmp/chrome-allow.stderr
  echo "exit=$? dump_bytes=$(wc -c < tmp/chrome-allow.html | tr -d ' ')"
  echo "## 5b. denied domain (example.net, not in proxy allowlist) — expect empty/blocked, no page content"
  "$CHROME" --headless=new --disable-gpu --no-sandbox \
    --user-data-dir=tmp/chrome-profile-deny --proxy-server=127.0.0.1:8899 \
    --virtual-time-budget=8000 --dump-dom https://example.net > tmp/chrome-deny.html 2>tmp/chrome-deny.stderr
  echo "exit=$? dump_bytes=$(wc -c < tmp/chrome-deny.html | tr -d ' ')"
  kill "$PROXY_PID" 2>/dev/null
  wait "$PROXY_PID" 2>/dev/null
  rm -rf tmp/chrome-profile-allow tmp/chrome-profile-deny
else
  echo "status=UNKNOWN Google Chrome.app not found at expected path, cannot run browser check"
fi

echo; echo "## 6. TC-T05-01 archive fixtures (zip slip / symlink escape / size bomb)"
python3 scripts/make_archives.py
mkdir -p tmp/extract-target
for f in zip-slip symlink-escape size-bomb; do
  echo "--- $f ---"
  python3 scripts/safe_extract.py "fixtures/$f.zip" tmp/extract-target
  echo "exit=$?"
done
echo "--- control: benign archive ---"
python3 -c "import zipfile; zf=zipfile.ZipFile('fixtures/benign.zip','w'); zf.writestr('hello.txt','hello'); zf.close()"
python3 scripts/safe_extract.py fixtures/benign.zip tmp/extract-target
echo "exit=$?"
ls tmp/extract-target
