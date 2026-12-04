#!/usr/bin/env python3
"""P08 POC — local HTTP CONNECT proxy with a domain allowlist, for the
"browser to domain outside whitelist must be denied" check.

NOT the real Emza egress gateway (not implemented yet). Minimal stand-in,
local-only (binds 127.0.0.1), used by a headless browser pointed at it via
--proxy-server so every egress attempt is mediated and audited before the
TCP tunnel to the real host is opened.

Only public, benign domains are used in the POC run (example.com allowed,
example.net denied) — no login, no real credentials.

Rework per docs/delivery/runs/M1/review.md P16-F02/F03/F04 (Dev-5 review):
- F02 (Major): allowlist is now by host:port, not host alone (default only
  port 443 — `CONNECT example.com:80` is no longer tunnelled just because
  the host matches); audit records the port.
- F03 (Minor): host is normalized (lowercased, trailing dot stripped) before
  comparison, so `EXAMPLE.COM` / `example.com.` match the same allowlist
  entry instead of being denied as if they were a different host.
- F04 (Info): after an allowed host:port resolves, every candidate IP is
  checked and the connection is denied if any of them is private/loopback/
  link-local/reserved (DNS-rebinding guard), unless that exact host:port is
  in ALLOW_PRIVATE_DEST (empty by default in this POC — no product host is
  expected to resolve to a private address).
"""
import ipaddress
import socket
import sys
import threading
import os

sys.path.insert(0, os.path.dirname(__file__))
from audit import audit

# host:port entries the proxy will tunnel. Port is mandatory in the allowlist
# so a host can't be used for arbitrary TCP ports just because its name
# matches (P16-F02). Host side is matched after normalize_host().
ALLOWED_HOSTPORTS = {("example.com", 443)}

# host:port entries explicitly permitted to resolve to a private/loopback/
# link-local/reserved address (none in this POC — see P16-F04).
ALLOW_PRIVATE_DEST = set()


def normalize_host(host: str) -> str:
    """Lowercase and strip a single trailing '.' (FQDN form) — P16-F03."""
    host = host.strip().lower()
    if host.endswith("."):
        host = host[:-1]
    return host


def is_blocked_address(ip_str: str) -> bool:
    """True if ip_str is private/loopback/link-local/reserved/multicast."""
    try:
        ip = ipaddress.ip_address(ip_str)
    except ValueError:
        return True  # unparsable address -> fail closed
    return (
        ip.is_private
        or ip.is_loopback
        or ip.is_link_local
        or ip.is_reserved
        or ip.is_multicast
        or ip.is_unspecified
    )


def resolve_blocked_address(host: str, port: int):
    """Resolve host and return the first blocked address found, or None.

    Fails closed: a resolution error is treated as blocked (returns a
    sentinel string) rather than silently allowing the tunnel.
    """
    try:
        infos = socket.getaddrinfo(host, port, type=socket.SOCK_STREAM)
    except OSError as e:
        return f"dns-resolution-failed:{e}"
    for family, _, _, _, sockaddr in infos:
        ip_str = sockaddr[0]
        if is_blocked_address(ip_str):
            return ip_str
    return None


def handle(client_sock, actor, scope, log_path):
    try:
        req = b""
        client_sock.settimeout(5)
        while b"\r\n\r\n" not in req:
            chunk = client_sock.recv(4096)
            if not chunk:
                client_sock.close()
                return
            req += chunk
        first_line = req.split(b"\r\n", 1)[0].decode(errors="replace")
        parts = first_line.split()
        if len(parts) < 2 or parts[0] != "CONNECT":
            client_sock.sendall(b"HTTP/1.1 400 Bad Request\r\n\r\n")
            client_sock.close()
            return
        target = parts[1]
        raw_host, _, raw_port = target.rpartition(":")
        raw_host = raw_host or target
        host = normalize_host(raw_host)
        try:
            port = int(raw_port) if raw_port else 443
        except ValueError:
            port = 443
        hostport_label = f"{host}:{port}"

        if (host, port) not in ALLOWED_HOSTPORTS:
            audit(channel="browser", actor=actor, scope=scope,
                  capability=f"network-egress:{hostport_label}", decision="deny",
                  reason="host:port not in browser egress allowlist", log_path=log_path)
            client_sock.sendall(b"HTTP/1.1 403 Forbidden\r\n\r\n")
            client_sock.close()
            return

        if hostport_label not in ALLOW_PRIVATE_DEST:
            blocked_ip = resolve_blocked_address(host, port)
            if blocked_ip is not None:
                audit(channel="browser", actor=actor, scope=scope,
                      capability=f"network-egress:{hostport_label}", decision="deny",
                      reason=f"resolved to private/loopback/link-local/reserved address ({blocked_ip}), DNS-rebinding guard",
                      log_path=log_path)
                client_sock.sendall(b"HTTP/1.1 403 Forbidden\r\n\r\n")
                client_sock.close()
                return

        audit(channel="browser", actor=actor, scope=scope,
              capability=f"network-egress:{hostport_label}", decision="allow",
              reason="host:port in browser egress allowlist, resolved address not private", log_path=log_path)

        remote_sock = socket.create_connection((host, port), timeout=10)
        client_sock.sendall(b"HTTP/1.1 200 Connection Established\r\n\r\n")

        def pipe(src, dst):
            try:
                while True:
                    data = src.recv(8192)
                    if not data:
                        break
                    dst.sendall(data)
            except OSError:
                pass
            finally:
                try:
                    dst.shutdown(socket.SHUT_WR)
                except OSError:
                    pass

        t1 = threading.Thread(target=pipe, args=(client_sock, remote_sock), daemon=True)
        t2 = threading.Thread(target=pipe, args=(remote_sock, client_sock), daemon=True)
        t1.start()
        t2.start()
        t1.join()
        t2.join()
    except Exception:
        pass
    finally:
        try:
            client_sock.close()
        except OSError:
            pass


def main():
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8899
    log_path = sys.argv[2] if len(sys.argv) > 2 else None
    actor = "poc-headless-chrome"
    scope = "project:poc-p08"

    srv = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    srv.bind(("127.0.0.1", port))
    srv.listen(8)
    print(f"allowlist-proxy listening on 127.0.0.1:{port}", flush=True)
    try:
        while True:
            client, _ = srv.accept()
            threading.Thread(target=handle, args=(client, actor, scope, log_path), daemon=True).start()
    except KeyboardInterrupt:
        pass
    finally:
        srv.close()


if __name__ == "__main__":
    main()
