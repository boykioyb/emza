#!/usr/bin/env python3
"""Chạy fixture P16-A bằng Chrome headless và proxy CONNECT của P08."""

import argparse
import base64
import json
import os
import selectors
import signal
import socket
import subprocess
import sys
import time
from collections import deque
from contextlib import contextmanager
from importlib.metadata import version
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.request import ProxyHandler, build_opener

try:
    from websockets.exceptions import WebSocketException
    from websockets.sync.client import connect
except ImportError:
    sys.exit(
        "Thiếu gói websockets==12.0. Tạo venv rồi chạy lại:\n"
        "  python3 -m venv .venv && .venv/bin/pip install -r requirements.txt\n"
        "  .venv/bin/python -B run.py"
    )

POC = Path(__file__).resolve().parent
PROXY = POC.parent / "P08-sandbox/scripts/allowlist-proxy.py"
FIXTURE = POC / "fixture-v1.html"
CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
ALLOWED = "https://example.com/"
DENIED = "https://example.net/"
NOTE = "Bản nháp P16 — xin chào"


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def save(out, name, value):
    (out / name).write_text(
        json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )


@contextmanager
def process(argv, out, stdout=subprocess.DEVNULL):
    with subprocess.Popen(
        argv, stdout=stdout, stderr=out, start_new_session=True
    ) as child:
        try:
            yield child
        finally:
            if child.poll() is None:
                os.killpg(child.pid, signal.SIGTERM)
                try:
                    child.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    os.killpg(child.pid, signal.SIGKILL)
                    child.wait(timeout=2)


def proxy_port():
    # P08 in đối số cổng, nên cổng 0 không cho biết cổng thực tế.
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        return listener.getsockname()[1]


def wait_for_proxy(child, port):
    with selectors.DefaultSelector() as selector:
        selector.register(child.stdout, selectors.EVENT_READ)
        require(selector.select(timeout=3), "P08 proxy startup timeout")
        ready = child.stdout.readline().decode("ascii").strip()
    require(
        ready == f"allowlist-proxy listening on 127.0.0.1:{port}",
        f"P08 proxy did not bind port {port} (exit={child.poll()})",
    )


def browser_port(child, profile):
    path = profile / "DevToolsActivePort"
    deadline = time.monotonic() + 8
    while time.monotonic() < deadline:
        require(
            child.poll() is None, f"Chrome exited during startup: {child.returncode}"
        )
        if path.exists():
            lines = path.read_text(encoding="ascii").splitlines()
            if lines and lines[0].isdigit():
                return int(lines[0])
        time.sleep(0.05)
    raise TimeoutError("Chrome startup timeout")


class Page:
    def __init__(self, websocket):
        self.socket = websocket
        self.deadline = time.monotonic() + 25
        self.request_id = 0
        self.events = deque(maxlen=256)

    def receive(self):
        remaining = self.deadline - time.monotonic()
        if remaining <= 0:
            raise TimeoutError("Chrome scenario deadline exceeded")
        return json.loads(self.socket.recv(timeout=remaining))

    def call(self, method, **params):
        self.request_id += 1
        self.socket.send(
            json.dumps(
                {
                    "id": self.request_id,
                    "method": method,
                    "params": params,
                }
            )
        )
        while True:
            message = self.receive()
            if message.get("id") == self.request_id:
                require("error" not in message, f"{method}: {message.get('error')}")
                return message["result"]
            if "method" in message:
                self.events.append(message)

    def event(self, method, **fields):
        while True:
            message = self.events.popleft() if self.events else self.receive()
            if message.get("method") != method:
                continue
            params = message["params"]
            if all(params.get(key) == value for key, value in fields.items()):
                return params

    def navigate(self, url):
        return self.call("Page.navigate", url=url)

    def click(self, node):
        box = self.call("DOM.getBoxModel", backendNodeId=node["backendDOMNodeId"])
        quad = box["model"]["border"]
        x = sum(quad[::2]) / 4
        y = sum(quad[1::2]) / 4
        for event_type in ("mousePressed", "mouseReleased"):
            self.call(
                "Input.dispatchMouseEvent",
                type=event_type,
                x=x,
                y=y,
                button="left",
                clickCount=1,
            )


def ax_nodes(page):
    return [
        node
        for node in page.call("Accessibility.getFullAXTree")["nodes"]
        if not node["ignored"]
    ]


def ax_value(node, key):
    return node.get(key, {}).get("value")


def control(nodes, role, name):
    matches = [
        node
        for node in nodes
        if ax_value(node, "role") == role and ax_value(node, "name") == name
    ]
    require(len(matches) == 1, f"Expected exactly one {role} named {name!r}")
    return matches[0]


def semantic(page, out):
    nav = page.navigate(FIXTURE.as_uri())
    require(
        "errorText" not in nav, f"Fixture navigation failed: {nav.get('errorText')}"
    )
    page.event("Page.lifecycleEvent", name="load", loaderId=nav["loaderId"])
    before = ax_nodes(page)
    save(out, "ax-before.json", before)
    control(before, "StaticText", "Chưa lưu")
    textbox = control(before, "textbox", "Nội dung ghi chú")
    require(not ax_value(textbox, "value"), "Fixture note was not initially empty")
    page.click(textbox)
    page.call("Input.insertText", text=NOTE)
    after_type = ax_nodes(page)
    textbox = control(after_type, "textbox", "Nội dung ghi chú")
    require(
        ax_value(textbox, "value") == NOTE,
        "AX textbox did not receive the expected text",
    )
    page.click(control(after_type, "button", "Lưu bản nháp"))
    after = ax_nodes(page)
    save(out, "ax-after.json", after)
    status = control(after, "status", "Trạng thái bản nháp")
    children = [node for node in after if node.get("parentId") == status["nodeId"]]
    control(children, "StaticText", f"Đã lưu: {NOTE}")
    png = page.call("Page.captureScreenshot", format="png")["data"]
    (out / "fixture.png").write_bytes(base64.b64decode(png))
    print(
        "PASS semantic fixture: textbox, click, Unicode input, button, live status",
        flush=True,
    )


def network_checks(page, out):
    page.call("Network.enable")
    page.call("Network.setCacheDisabled", cacheDisabled=True)
    allowed = page.navigate(ALLOWED)
    network = {"allow_error": allowed.get("errorText")}
    if "errorText" not in allowed:
        response = page.event(
            "Network.responseReceived", type="Document", loaderId=allowed["loaderId"]
        )["response"]
        network["allowed_response"] = {
            key: response[key] for key in ("url", "status", "fromDiskCache")
        }
        page.event("Page.lifecycleEvent", name="load", loaderId=allowed["loaderId"])
        title = page.call(
            "Runtime.evaluate", expression="document.title", returnByValue=True
        )
        network["allowed_title"] = title["result"].get("value")
    denied = page.navigate(DENIED)
    network["deny_error"] = denied.get("errorText")
    save(out, "network.json", network)
    return network


def proxy_checks(network, out):
    records = [
        json.loads(line)
        for line in (out / "proxy-audit.jsonl").read_text(encoding="utf-8").splitlines()
    ]
    decisions = {
        (row["capability"], row["decision"])
        for row in records
        if row["channel"] == "browser" and row["actor"] and row["scope"] and row["ts"]
    }
    require(
        network.get("allowed_response")
        == {"url": ALLOWED, "status": 200, "fromDiskCache": False}
        and network.get("allowed_title") == "Example Domain"
        and ("network-egress:example.com:443", "allow") in decisions,
        f"HTTPS allow: expected loaded Example Domain and audit allow, observed {network}",
    )
    print(
        "PASS proxy allow: example.com HTTP 200, page loaded + audit allow", flush=True
    )
    require(
        network["deny_error"] == "net::ERR_TUNNEL_CONNECTION_FAILED"
        and ("network-egress:example.net:443", "deny") in decisions,
        f"HTTPS deny: expected tunnel failure and audit deny, observed {network}",
    )
    require(
        all(
            row["decision"] == "deny"
            or row["capability"] == "network-egress:example.com:443"
            for row in records
        ),
        "P08 audit contained an unexpected allow",
    )
    print("PASS proxy deny: example.net tunnel failure + audit deny", flush=True)


def run(chrome, out):
    require(
        version("websockets") == "12.0",
        "Use websockets==12.0, the version tested by P16",
    )
    print(
        subprocess.check_output([chrome, "--version"], text=True, timeout=3).strip(),
        flush=True,
    )
    with TemporaryDirectory(prefix="emza-p16-") as directory:
        temp = Path(directory)
        profile = temp / "profile"
        require(not profile.exists(), "Chrome profile must be fresh")
        port = proxy_port()
        proxy_argv = [
            sys.executable,
            "-B",
            str(PROXY),
            str(port),
            str(out / "proxy-audit.jsonl"),
        ]
        browser_argv = [
            chrome,
            "--headless",
            "--no-first-run",
            "--no-default-browser-check",
            "--disable-background-networking",
            "--disable-component-update",
            "--disable-sync",
            "--disable-quic",
            "--remote-debugging-address=127.0.0.1",
            "--remote-debugging-port=0",
            f"--user-data-dir={profile}",
            f"--proxy-server=http://127.0.0.1:{port}",
            "--proxy-bypass-list=<-loopback>",
            "--window-size=800,600",
            "about:blank",
        ]
        save(
            out,
            "launch.json",
            {
                "profile_absent_before_launch": True,
                "proxy": proxy_argv,
                "chrome": browser_argv,
            },
        )
        with (
            (out / "process-stderr.log").open("xb") as stderr,
            process(proxy_argv, stderr, stdout=subprocess.PIPE) as proxy,
        ):
            wait_for_proxy(proxy, port)
            with process(browser_argv, stderr) as browser:
                local_port = browser_port(browser, profile)
                http = build_opener(ProxyHandler({}))
                root = f"http://127.0.0.1:{local_port}/json"
                with http.open(root + "/version", timeout=2) as response:
                    metadata = json.load(response)
                with http.open(root + "/list", timeout=2) as response:
                    targets = json.load(response)
                endpoint = next(
                    target["webSocketDebuggerUrl"]
                    for target in targets
                    if target["type"] == "page" and target["url"] == "about:blank"
                )
                require(
                    endpoint.startswith(f"ws://127.0.0.1:{local_port}/devtools/page/"),
                    "Unexpected Chrome target address",
                )
                require(
                    "HeadlessChrome/" in metadata["User-Agent"],
                    "Chrome did not report HeadlessChrome",
                )
                print(
                    f"PASS headless: {metadata['Browser']} CDP {metadata['Protocol-Version']}",
                    flush=True,
                )
                with connect(endpoint, open_timeout=3, close_timeout=1) as websocket:
                    page = Page(websocket)
                    page.call("Page.enable")
                    page.call("Page.setLifecycleEventsEnabled", enabled=True)
                    page.call("Accessibility.enable")
                    semantic(page, out)
                    network = network_checks(page, out)
                require(
                    (profile / "Local State").is_file(),
                    "Chrome did not initialize the requested dedicated profile",
                )
    require(not profile.exists(), "Dedicated profile still exists after cleanup")
    print(
        "PASS dedicated profile: fresh before launch, initialized by Chrome, removed",
        flush=True,
    )
    proxy_checks(network, out)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--chrome", default=CHROME)
    parser.add_argument(
        "--evidence",
        type=Path,
        required=True,
        help="Thư mục kết quả mới, không ghi đè lượt trước",
    )
    args = parser.parse_args()
    args.evidence.mkdir(parents=True, exist_ok=False)
    try:
        run(args.chrome, args.evidence.resolve())
    except (
        OSError,
        RuntimeError,
        ValueError,
        StopIteration,
        subprocess.SubprocessError,
        WebSocketException,
    ) as error:
        print(f"FAIL {type(error).__name__}: {error}", file=sys.stderr, flush=True)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
