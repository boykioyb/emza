"""Validate the replay fixtures (and, optionally, the lines the adapter sent) against the full JSON
Schema that `codex app-server generate-json-schema --out <DIR>` writes for the CLI in use.

    python3 -I validate.py --schema-dir <DIR> [--sent <FILE of lines the adapter wrote>]

Needs the Python `jsonschema` package (P03's probe used it too). No network, no CLI run: it only
reads files. Exit 0 when every frame is valid, 1 otherwise. A frame with no schema known to this
script is listed as SKIPPED, never counted as valid.
"""
import argparse
import json
import os
import sys

from jsonschema import Draft7Validator

RESULT = {
    "initialize": "v1/InitializeResponse.json",
    "account/read": "v2/GetAccountResponse.json",
    "account/rateLimits/read": "v2/GetAccountRateLimitsResponse.json",
    "model/list": "v2/ModelListResponse.json",
    "modelProvider/capabilities/read": "v2/ModelProviderCapabilitiesReadResponse.json",
    "thread/start": "v2/ThreadStartResponse.json",
    "thread/resume": "v2/ThreadResumeResponse.json",
    "turn/start": "v2/TurnStartResponse.json",
    "turn/interrupt": "v2/TurnInterruptResponse.json",
}
PARAMS = {
    "initialize": "v1/InitializeParams.json",
    "account/read": "v2/GetAccountParams.json",
    "account/rateLimits/read": "v2/NullableGetAccountRateLimitsParams.json",
    "model/list": "v2/ModelListParams.json",
    "modelProvider/capabilities/read": "v2/ModelProviderCapabilitiesReadParams.json",
    "thread/start": "v2/ThreadStartParams.json",
    "thread/resume": "v2/ThreadResumeParams.json",
    "turn/start": "v2/TurnStartParams.json",
    "turn/interrupt": "v2/TurnInterruptParams.json",
}
NOTIFICATION = {
    "turn/started": "v2/TurnStartedNotification.json",
    "turn/completed": "v2/TurnCompletedNotification.json",
    "item/agentMessage/delta": "v2/AgentMessageDeltaNotification.json",
    "thread/tokenUsage/updated": "v2/ThreadTokenUsageUpdatedNotification.json",
    "error": "v2/ErrorNotification.json",
}
SERVER_REQUEST = {
    "item/commandExecution/requestApproval": "CommandExecutionRequestApprovalParams.json",
    "item/fileChange/requestApproval": "FileChangeRequestApprovalParams.json",
    "account/chatgptAuthTokens/refresh": "ChatgptAuthTokensRefreshParams.json",
    "item/tool/call": "DynamicToolCallParams.json",
    "mcpServer/elicitation/request": "McpServerElicitationRequestParams.json",
}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--schema-dir", required=True)
    ap.add_argument("--sent")
    ap.add_argument("--replay-dir", default=os.path.join(os.path.dirname(__file__), "replay"))
    args = ap.parse_args()
    cache = {}
    counts = {"valid": 0, "invalid": 0, "skipped": 0}

    def check(label, rel, instance):
        if rel is None:
            counts["skipped"] += 1
            print(f"SKIPPED {label}")
            return
        if rel not in cache:
            with open(os.path.join(args.schema_dir, rel), encoding="utf-8") as f:
                cache[rel] = Draft7Validator(json.load(f))
        errors = sorted(cache[rel].iter_errors(instance), key=lambda e: list(e.path))
        if errors:
            counts["invalid"] += 1
            print(f"INVALID {label}: {errors[0].message[:200]} at {list(errors[0].path)}")
        else:
            counts["valid"] += 1
            print(f"ok      {label}")

    for name in sorted(os.listdir(args.replay_dir)):
        if not name.endswith(".jsonl"):
            continue
        with open(os.path.join(args.replay_dir, name), encoding="utf-8") as f:
            for n, line in enumerate(f, 1):
                step = json.loads(line)
                where = f"{name}:{n}"
                method = step["expect"]
                if "result" in step:
                    check(f"{where} result of {method}", RESULT.get(method), step["result"])
                for item in step.get("then", []):
                    if not isinstance(item, dict):
                        counts["skipped"] += 1
                        print(f"SKIPPED {where} then: a line that is not JSON, on purpose")
                    elif "id" in item and "method" in item:
                        check(f"{where} server request {item['method']}", SERVER_REQUEST.get(item["method"]), item.get("params"))
                    else:
                        check(f"{where} notification {item['method']}", NOTIFICATION.get(item["method"]), item.get("params"))

    if args.sent:
        with open(args.sent, encoding="utf-8") as f:
            for n, line in enumerate(f, 1):
                msg = json.loads(line)
                if "method" in msg and "id" in msg:
                    check(f"sent:{n} {msg['method']} params", PARAMS.get(msg["method"]), msg.get("params"))

    print(counts)
    return 1 if counts["invalid"] else 0


if __name__ == "__main__":
    sys.exit(main())
