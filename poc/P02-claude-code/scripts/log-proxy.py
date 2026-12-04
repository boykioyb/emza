#!/usr/bin/env python3
"""P02-F01 — local HTTP CONNECT proxy to observe CLI egress without MITM/TLS
decryption. Two modes, chosen by argv[1]:
  log       - allow every CONNECT (forward the tunnel), just record hostname.
  deny-all  - refuse every CONNECT with 403, record hostname, never forward.

Not the real Emza egress gateway. Local-only (127.0.0.1). Adapted from
poc/P08-sandbox/scripts/allowlist-proxy.py's CONNECT handling; standalone
copy here so P08's files stay untouched.

Usage: log-proxy.py <log|deny-all> <port> <out-jsonl-path>
"""
import json
import socket
import sys
import threading
import time

MODE = sys.argv[1]
PORT = int(sys.argv[2])
OUT = sys.argv[3]
_lock = threading.Lock()


def record(host, port, decision):
    with _lock:
        with open(OUT, "a") as f:
            f.write(json.dumps({
                "ts": time.time(), "host": host, "port": port,
                "mode": MODE, "decision": decision,
            }) + "\n")


def handle(client_sock):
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
            # Non-CONNECT (plain HTTP via proxy) - log target from request line, deny.
            record(first_line, None, "deny-non-connect")
            client_sock.sendall(b"HTTP/1.1 501 Not Implemented\r\n\r\n")
            client_sock.close()
            return
        target = parts[1]
        host, _, port_s = target.partition(":")
        port = int(port_s or 443)

        if MODE == "deny-all":
            record(host, port, "deny")
            client_sock.sendall(b"HTTP/1.1 403 Forbidden\r\n\r\n")
            client_sock.close()
            return

        record(host, port, "allow")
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
    except Exception as e:
        record("EXCEPTION", None, str(e))
    finally:
        try:
            client_sock.close()
        except OSError:
            pass


def main():
    srv = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    srv.bind(("127.0.0.1", PORT))
    srv.listen(16)
    print(f"log-proxy mode={MODE} listening on 127.0.0.1:{PORT} -> {OUT}", flush=True)
    try:
        while True:
            client, _ = srv.accept()
            threading.Thread(target=handle, args=(client,), daemon=True).start()
    except KeyboardInterrupt:
        pass
    finally:
        srv.close()


if __name__ == "__main__":
    main()
