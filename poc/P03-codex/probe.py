#!/usr/bin/env python3
"""Run only offline metadata and read-only, logged-out RPCs on the pinned binary."""

import json
import os
from pathlib import Path
import pwd
import re
import select
import signal
import subprocess
import sys
import tempfile
import time

PIN = "codex-cli 0.167.0"
AUTH_ERROR = "codex account authentication required to read rate limits"
DEADLINE_SECONDS = 15
MAX_REPLY_BYTES = 1024 * 1024


class ProbeFailure(Exception):
    """A failure with a predefined diagnostic safe to share."""


def require(condition, label):
    if not condition:
        raise ProbeFailure(label)


def versioned_schema(codex, root, common):
    output = root / "schema"
    output.mkdir()
    command = [*codex, "app-server", "generate-json-schema", "--out", str(output)]
    result = subprocess.run(command, **common)
    print(f"app-server generate-json-schema --out <TMP>/schema exit={result.returncode}")
    require(result.returncode == 0, "schema generation failed")
    response = json.loads((output / "v1/InitializeResponse.json").read_text())
    fields = sorted(response["properties"])
    require(fields == ["codexHome", "platformFamily", "platformOs", "userAgent"],
            "unexpected initialize response schema")
    print(f"schema files={len(list(output.rglob('*.json')))} initialize_fields={fields}")

    def request_names(directory):
        schema = json.loads((directory / "ClientRequest.json").read_text())
        return {entry["properties"]["method"]["enum"][0] for entry in schema["oneOf"]}

    names = request_names(output)
    expected = {"initialize", "account/read", "account/rateLimits/read",
                "model/list", "turn/interrupt", "thread/resume",
                "modelProvider/capabilities/read"}
    require(expected <= names, "expected RPC missing from generated schema")
    extended = root / "schema-experimental"
    extended.mkdir()
    result = subprocess.run(
        [*codex, "app-server", "generate-json-schema", "--out", str(extended), "--experimental"],
        **common,
    )
    print(f"app-server generate-json-schema --out <TMP>/schema-experimental --experimental exit={result.returncode}")
    require(result.returncode == 0, "experimental schema generation failed")
    all_names = request_names(extended)
    version_methods = sorted(method for method in all_names if "version" in method.lower())
    require(not version_methods, "version RPC present; inspect schema before probing")
    print(f"request_catalog standard={len(names)} including_experimental={len(all_names)} version_rpc=absent")
    return output


def assert_fixture_schema(schema, fixture_root, recorded):
    from jsonschema.exceptions import ValidationError
    from jsonschema.validators import validator_for

    fixture = (fixture_root / "recorded-no-account.jsonl").read_text().splitlines()
    require([json.loads(line) for line in fixture] == recorded, "recorded fixture differs from probe")

    def validate(name, value):
        specification = json.loads((schema / name).read_text())
        try:
            validator_for(specification)(specification).validate(value)
        except ValidationError:
            raise ProbeFailure(f"fixture does not match {name}") from None

    mapping = {
        "turn/started": "v2/TurnStartedNotification.json",
        "item/agentMessage/delta": "v2/AgentMessageDeltaNotification.json",
        "turn/completed": "v2/TurnCompletedNotification.json",
        "remoteControl/status/changed": "v2/RemoteControlStatusChangedNotification.json",
    }
    count = 0
    for file in sorted(fixture_root.glob("mock-*.jsonl")):
        for line in file.read_text().splitlines():
            direction, message = next(iter(json.loads(line).items()))
            if direction == "send":
                validate("ClientRequest.json", message)
            elif "method" in message:
                validate(mapping[message["method"]], message["params"])
            else:
                response = {5: "v2/ModelProviderCapabilitiesReadResponse.json",
                            10: "v2/TurnInterruptResponse.json",
                            20: "v2/ThreadResumeResponse.json"}[message["id"]]
                validate(response, message["result"])
            count += 1
    require(count > 0, "no fixture frames checked")
    print(f"fixture_schema_validation=PASS mock_frames={count} recorded_rows={len(recorded)}")


class Replies:
    """Read bounded JSONL without waiting indefinitely for a partial line."""

    def __init__(self, pipe):
        self.fd = pipe.fileno()
        self.pending = bytearray()

    def read_for(self, request_id):
        deadline = time.monotonic() + DEADLINE_SECONDS
        count = 0
        while count < 64:
            remaining = deadline - time.monotonic()
            require(remaining > 0, "RPC deadline exceeded")
            newline = self.pending.find(b"\n")
            if newline >= 0:
                require(newline <= MAX_REPLY_BYTES, "oversized reply")
                frame = json.loads(self.pending[:newline])
                del self.pending[:newline + 1]
                if frame.get("id") == request_id and "method" not in frame:
                    return frame
                count += 1
                continue
            require(len(self.pending) <= MAX_REPLY_BYTES, "oversized partial reply")
            require(select.select([self.fd], [], [], remaining)[0], "RPC deadline exceeded")
            chunk = os.read(self.fd, 4096)
            require(chunk, "app-server closed stdout before reply")
            self.pending.extend(chunk)
        raise ProbeFailure("too many frames before RPC response")


def readonly_rpc(codex, env, root):
    command = [*codex, "app-server", "--strict-config", "--listen", "stdio://"]
    with subprocess.Popen(
        command, cwd=root, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL, start_new_session=True,
    ) as proc:
        reader = Replies(proc.stdout)

        def send(message):
            proc.stdin.write(json.dumps(message).encode() + b"\n")
            proc.stdin.flush()

        def request(request_id, method, params=None):
            message = {"id": request_id, "method": method}
            if params is not None:
                message["params"] = params
            send(message)
            return reader.read_for(request_id)

        try:
            initialization = request(1, "initialize", {
                "clientInfo": {"name": "emza_poc", "version": "0.0.0"},
            })["result"]
            expected = {"codexHome", "platformFamily", "platformOs", "userAgent"}
            require(set(initialization) == expected, "unexpected initialize fields")
            require(Path(initialization["codexHome"]).resolve() == Path(env["CODEX_HOME"]),
                    "initialize reported an unexpected home")
            send({"method": "initialized"})

            account = request(2, "account/read", {"refreshToken": False})["result"]
            require("account" in account and account["account"] is None
                    and account["requiresOpenaiAuth"] is True, "expected a logged-out account")
            auth = request(3, "account/rateLimits/read")["error"]
            require(auth.get("message") == AUTH_ERROR and auth.get("code") == -32600,
                    "expected pinned auth error")
            models = request(4, "model/list", {})["result"]["data"]
            require(isinstance(models, list), "expected model list")
            model_count = len(models)

            capability = request(5, "modelProvider/capabilities/read", {})
            cap_fields = ("imageGeneration", "webSearch")
            if "result" in capability and "error" not in capability:
                payload = capability["result"]
                require(all(type(payload.get(key)) is bool for key in cap_fields),
                        "unexpected provider capability fields")
                evidence = {"id": 5, "result": {key: payload[key] for key in cap_fields}}
            else:
                code = capability.get("error", {}).get("code")
                print(f"modelProvider/capabilities/read error_code={code if type(code) is int else 'unknown'}")
                raise ProbeFailure("capability RPC failed; raw message omitted")

            proc.stdin.close()
            code = proc.wait(timeout=DEADLINE_SECONDS)
            print(f"app-server --strict-config --listen stdio:// exit={code}")
            require(code == 0, "app-server exit was not clean")
        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGKILL)
                proc.wait(timeout=DEADLINE_SECONDS)

    # Project safe fields and render known values only. Avoid raw replies and paths.
    records = [
        {"id": 1, "result": {key: "<TMP_CODEX_HOME>" if key == "codexHome" else "<REDACTED>"
                              for key in sorted(expected)}},
        {"id": 2, "result": {"account": None, "requiresOpenaiAuth": True}},
        {"id": 3, "error": {"code": -32600, "message": AUTH_ERROR}},
        evidence,
    ]
    for record in records:
        print(json.dumps(record, separators=(",", ":")))
    print(f"id=4 method=model/list count={model_count} network=denied")
    return records


def main(binary, validate_fixtures):
    host_home = Path(pwd.getpwuid(os.getuid()).pw_dir)
    protected = " ".join(f"(subpath {json.dumps(str(path))})" for path in
                         (host_home / ".codex", host_home / "Library/Keychains"))
    profile = f"""(version 1)
    (allow default)
    (deny network*)
    (deny file-read* {protected})
    """
    with tempfile.TemporaryDirectory(prefix="emza-p03-") as directory:
        root = Path(directory).resolve()
        for name in ("home", "codex", "work", "tmp"):
            (root / name).mkdir(mode=0o700)
        (root / "codex/config.toml").write_text(
            'cli_auth_credentials_store = "file"\n[analytics]\nenabled = false\n'
        )
        env = {
            "PATH": "/usr/bin:/bin",
            "HOME": str(root / "home"),
            "CODEX_HOME": str(root / "codex"),
            "TMPDIR": str(root / "tmp"),
            "LC_ALL": "C",
        }
        common = dict(env=env, cwd=root / "work", timeout=DEADLINE_SECONDS, capture_output=True)
        sandbox = ["/usr/bin/sandbox-exec", "-p", profile]
        # Verify this profile denies socket access before starting the CLI.
        check = subprocess.run(
            [*sandbox, sys.executable, "-I", "-c",
             "import socket; socket.socket().connect(('127.0.0.1', 9))"],
            **common,
        )
        require(check.returncode == 1 and b"PermissionError" in check.stderr,
                "network-deny check failed")
        print("sandbox socket check exit=1 PermissionError")

        codex = [*sandbox, str(binary.resolve(strict=True))]
        for args, expected_exit, marker in [
            (["--version"], 0, PIN),
            (["--help"], 0, "Usage: codex"),
            (["app-server", "--help"], 0, "[experimental] Run the app server"),
            (["app-server", "generate-json-schema", "--help"], 0, "Usage: codex app-server generate-json-schema"),
            (["login", "--help"], 0, "status"),
            (["login", "status"], 1, "Not logged in"),
        ]:
            result = subprocess.run([*codex, *args], **common)
            output = (result.stdout + result.stderr).decode(errors="replace")
            pattern = r"(?m)^\s*" + re.escape(marker)
            if args == ["--version"]:
                pattern += r"\s*$"
            matches = re.search(pattern, output) is not None
            print(f"codex {' '.join(args)} exit={result.returncode}"
                  + (f" output={marker}" if matches else " expected_output=missing"))
            require(result.returncode == expected_exit and matches, f"unexpected {' '.join(args)} result")
        require(not (root / "codex/auth.json").exists(), "unexpected auth file before RPC")
        schema = versioned_schema(codex, root, common)
        recorded = readonly_rpc(codex, env, root / "work")
        require(not (root / "codex/auth.json").exists(), "unexpected auth file after RPC")
        print("logged-out file store: auth.json absent before and after")
        if validate_fixtures:
            assert_fixture_schema(schema, Path(__file__).parent / "fixtures", recorded)
    print("P03.real=BLOCKED-USER stage=M3 command=not-run")


if __name__ == "__main__":
    import argparse

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, help="installed native Codex 0.167.0 binary")
    parser.add_argument("--validate-fixtures", action="store_true",
                        help="validate mock frames with locally installed Python jsonschema")
    args = parser.parse_args()
    try:
        main(args.binary, args.validate_fixtures)
    except ProbeFailure as error:
        print(f"probe failed ({error})", file=sys.stderr)
        raise SystemExit(1) from None
    except (ImportError, OSError, ValueError, KeyError, TypeError, subprocess.TimeoutExpired) as error:
        print(f"probe failed ({type(error).__name__}); raw output omitted", file=sys.stderr)
        raise SystemExit(1) from None
