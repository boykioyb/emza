# ADR-0004: IPC/RPC transport và versioning

- **Status:** proposed · needs-POC — trước M2: `P10` (UDS + mTLS loopback); phần remote (`ADR-0004.remote`) trước M5: `P11.remote` (node theo `dependency-graph.md` §2.4)
- **Owner:** TL · POC executor đề xuất: Dev-1 (Backend tích hợp & hàng đợi)
- **Nguồn:** decisions.md (open ADR #4), R02, `docs/architecture/system.md`, `cluster.md`, `docs/engineering/protocol-events.md`
- **Ngày:** 2026-12-01 (M0-T02)
- **Gate:** đóng trước M2 (daemon, protocol crate); phần remote trước M5

## Context
Local IPC và remote RPC dùng chung application contract. Đóng UI không dừng job; reconnect phải replay event qua cursor, phát hiện gap, resync snapshot. Mọi request authenticated, principal suy ra từ kết nối đã xác thực. Spec nêu ứng viên Tokio, Axum, tonic, rustls, Unix socket; tonic/gRPC là ứng viên "validate M1". Node mở kết nối ra ngoài (không mở port public).

Version và API thư viện: **UNKNOWN** cho tới M0-T04 (DevOps) và P10. ADR này chưa kiểm upstream tonic/axum.

## Alternatives
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | gRPC (tonic + prost) qua Unix domain socket (local) và mTLS TCP (remote), proto `emza.v1` | Schema evolution rõ (reserve tag), server streaming, codegen typed, deadline/metadata chuẩn | Codegen/build phức tạp hơn; debug khó hơn JSON |
| B | JSON-RPC 2.0 qua UDS/WebSocket (serde) | Đơn giản, dễ debug; giống Codex app-server | Tự xây versioning/streaming/backpressure; schema yếu |
| C | HTTP REST + SSE (Axum) | Quen thuộc | Streaming hai chiều kém; hai kiểu contract |
| D | Cap'n Proto / framing tự viết | Hiệu năng | Hệ sinh thái nhỏ, chi phí tự làm |

## Trade-offs
A khớp sẵn quy tắc trong `protocol-events.md` (reserve field, unknown enum, deadline, stream). B rẻ hơn lúc đầu nhưng phải tự làm phần mà A có sẵn. Local và remote cùng một transport để tránh hai code path (rule "no duplicated local/remote logic").

## Decision dự kiến
1. **A**: một contract proto `emza.v1`, hai binding: UDS (local, kiểm peer credential + file permission) và mTLS TCP (remote, qua LAN/VPN, vẫn TLS).
2. Handshake bắt buộc: client gửi version range + capability; server trả version chọn + capability; không khớp → lỗi có mã ổn định.
3. Event stream: server streaming với `cursor`; client reconnect bằng cursor cuối, server báo `gap` → client lấy snapshot. Giới hạn message size, rate, backpressure; cancel lan truyền.
4. Node → control plane là kết nối outbound của node; terminal/file stream đi qua control plane (không mở port node).
5. Local mode: một daemon (`emza-server`) chứa luôn vai trò node in-process; UI là process riêng nối qua UDS. Chốt sau P10.
6. Wire DTO ở `crates/protocol`; client typed ở `crates/client` (đề xuất tại ADR-0015) để desktop/cli/supervisor không kéo application vào.
7. *(Đề xuất M1 từ P11, chờ PO chốt.)* Lấy bản P11 của Dev-1 làm tham chiếu và dùng script đo của DevOps. Process node theo một hợp đồng exit code + mã wire chung; enum nằm trong `crates/protocol` từ M2, `apps/node` dùng ở M5. Chi tiết ở mục "POC evidence / rủi ro".

## Consequences
Cần `protoc`/build script hoặc pure-Rust codegen (kiểm ở M1). Contract fixture cho old/new version, duplicate, reconnect, stale lease (P10/P12). Nếu tonic không hỗ trợ tốt UDS/streaming theo yêu cầu → cân nhắc B, cập nhật ADR.

## POC để đóng
- **P10**: đóng UI khi job chạy, reconnect, replay theo cursor, phát hiện gap, đo latency/backpressure qua UDS.
- **P11**: hai Mac Mini, mTLS enrollment, heartbeat, node outbound. *Phần remote (`ADR-0004.remote`): chỉ chặn M5; phần local (UDS, handshake, cursor) đóng bằng P10 trước M2.*

## POC evidence / rủi ro (M1, cập nhật 2026-12-01)
Status giữ **proposed · needs-POC**. Mục này chỉ ghi P11 local. Kết quả P10 (`docs/poc/results/P10.md`) chưa ghi vào ADR này; P10.md ghi rõ phương án A (tonic) chưa được thử.

### P11 local: hai bản cài đặt trùng nhau
Theo `docs/poc/results/P11.md`, cả hai bản PASS ở phạm vi 1 máy, nhãn PROVISIONAL. `P11.remote` đang BLOCKED-USER nên không đóng được `ADR-0004.remote`.
- **Dev-1**, `poc/P11-multinode/` (crate `p11-multinode`). TL chạy lại lúc 2026-12-01 ~15:15 +07 bằng `CARGO_TARGET_DIR=<tmp> cargo test --offline -- --nocapture`: **exit 0**, `4 passed`, node bị revoke thoát `Some(77)`. Các assert exit 78 (token sai, token hết hạn, token đã dùng, enroll lại id đã bị revoke) đều qua.
- **DevOps**, `poc/P11-multinode/harness/` + `scripts/`. TL chỉ đọc source, không chạy lại, vì `run-local.sh` ghi đè `evidence/last-run.txt`. File đó hiện là lượt 08:04:48Z (detect 1621/1879/1902 ms, revoke 256 ms), khác số trong bảng của P11.md (lượt 08:02Z: 1666/1871/1961 ms, 182 ms).

| Tiêu chí | Dev-1 | DevOps |
|---|---|---|
| Framing | dùng lại crate P10 `p10-daemon-ipc` (JSON-lines, 64 KiB) | tự viết (`harness/src/util.rs`) |
| Chặn cert đã revoke | trong handshake (verifier bọc `WebPkiClientVerifier`, `src/pki.rs:113-137`) **và** ở mỗi request | sau handshake: cert CA hợp lệ vẫn qua TLS, rồi CP mới đóng kết nối (`harness/src/bin/p11-control.rs:300-305`) |
| Cấu trúc | lib (`cp.rs`, `node.rs`) + bin mỏng; test Rust spawn process thật | binary đơn khối (`p11-control.rs`, 459 dòng) + bash |
| Kiểm exit code | assert mã thoát thật (77, 78) | grep dòng log `REVOKED by control plane` (`scripts/run-local.sh:108`), không assert mã 3 |
| Token enroll | test-grade (thời gian + bộ đếm) | `/dev/urandom` |
| Đo liveness | 1 mẫu (618 ms, hb 100 ms / ngưỡng 700 ms) | 5 vòng kill, min/median/max, có cửa sổ kỳ vọng |
| Đo revoke | phía CP (0.08–0.09 ms) | phía node, theo chu kỳ heartbeat |
| Admin | UDS 0600, chưa có CLI | UDS 0600 + `p11-ctl`, status JSON cho script |

Cả hai bản cùng có ba lỗ hổng (đọc source, chưa chạy riêng từng ca):
- **Node bị revoke rồi được khởi động lại thì kết nối lại mãi, không thoát.** Bản Dev-1: handshake bị từ chối với alert chung `HandshakeFailure`, và `src/node.rs` coi đó như mất mạng. Bản DevOps: CP đóng kết nối mà không gửi frame. P11.md ghi bản DevOps có `rejected_after_revoke>=2` sau 1.2 s, khớp với vòng lặp này.
- **Lỗi tạm bị coi như lỗi vĩnh viễn.** CP không tới được lúc enroll thì bản Dev-1 thoát 78; bản DevOps panic vì `unwrap` trên kết nối TCP (exit 101).
- **File thừa.** `src/bin/p11-control.rs` và `src/bin/p11-ctl.rs` trong crate của Dev-1 là bản cũ của harness DevOps, không nằm trong `[[bin]]` (`autobins = false`).

### Đề xuất 1: bản tham chiếu cho M2/M5 (proposed, PO chốt)
**Hợp nhất có chủ đích:** code tham chiếu là bản của **Dev-1**; công cụ đo là **script của DevOps**, trỏ sang binary của Dev-1. Crate `harness/` không làm tham chiếu.

Lý do:
1. Bản Dev-1 dùng lại framing P10, nên local và remote đi chung một đường code (Trade-offs ở trên, rule "no duplicated local/remote logic"). Bản DevOps có framing riêng.
2. Bản Dev-1 chặn cert đã revoke ngay trong handshake, nên cert đó không chạm tới tầng ứng dụng. Điều này khớp `protocol-events.md`: "principal derived from verified connection".
3. Lib/bin tách riêng và test assert mã thoát thật, nên chuyển thẳng được thành contract test cho `crates/protocol` (M2) và `crates/cluster` (M5).
4. Script DevOps là black-box ở mức process (start/stop/kill, phân phối thời gian detect, đo revoke phía node). Đây đúng là thứ cần mang sang `P11.remote` trên 2 Mac Mini, nơi test Rust chạy dưới một process cha không dùng được.
5. Bản tham chiếu nhận thêm hai điểm mạnh của bản DevOps: token từ CSPRNG và đo nhiều vòng.

Chọn bản tham chiếu **không** chốt các điểm sau:
- JSON-lines thay gRPC: #1 vẫn chờ, tonic chưa thử.
- Ngưỡng heartbeat: cả hai đang là giá trị thử; thuộc ADR-0007 / P12.
- Enroll bằng CSR với key sinh trên node (ADR-0010 #2): hiện cả hai bản để CP sinh key cho node.

Việc theo sau (Dev-1/DevOps làm, TL review):
- **Dev-1:**
  - Thêm `p11-ctl` mỏng trên admin UDS, có status JSON đủ các trường script cần (`nodes.*.revoke_ms`, `first_rejected_ms`, `last_accepted_ms`, `rejected_after_revoke`, `counters.*`).
  - Áp hợp đồng ở Đề xuất 2.
  - Chuyển token sang CSPRNG.
  - Xoá 2 file thừa trong `src/bin/`.
- **DevOps:**
  - Cho `scripts/lib.sh` trỏ sang binary của Dev-1.
  - Assert mã thoát thật, không grep log.
  - Ghi evidence theo timestamp, không ghi đè.
  - Khi script đã chạy được trên bản Dev-1 thì đánh dấu `harness/` là lưu trữ.

### Đề xuất 2: hợp đồng exit code process node, v1 (proposed, PO chốt)
Nguyên tắc:
1. **Exit code chỉ dùng cho trạng thái cuối**, tức trạng thái cần người can thiệp hoặc nâng cấp thì node mới chạy tiếp được. Với lỗi tạm (CP không tới được, mất mạng, timeout handshake), node **không thoát**: tự retry với backoff có trần cộng jitter, và báo `cp_unreachable` qua log/health.
2. **Dùng mã `sysexits.h`** (có trong macOS SDK, `usr/include/sysexits.h`). Header ghi: "Error numbers begin at EX__BASE to reduce the possibility of clashing with other exit statuses". Dải này tránh được 1/2 (mã chung, usage), 101 (panic Rust; TL đã kiểm `panic!` → exit 101 với rustc 1.94.1) và 126/127/128+n (shell). Giữ 77 của Dev-1 vì trùng `EX_NOPERM`.
3. **Mỗi exit đi kèm một mã wire ổn định** (`protocol-events.md`: "stable machine code + safe message + retryable flag") và một dòng log có cấu trúc ghi ngay trước khi thoát. Mã wire giữ các tên mà cả hai bản đang dùng chung: `token_invalid`, `token_expired`, `token_used`, `revoked`.
4. **Revoke phải nhận ra được ngay ở handshake.** Verifier của CP trả `rustls::Error::InvalidCertificate(CertificateError::Revoked)` thay cho `Error::General`. rustls 0.23.46 ánh xạ lỗi này thành alert TLS `certificate_revoked` (`src/error.rs:639`; đã đọc source, chưa chạy). Node nhận alert đó thì thoát 77.
5. **Trạng thái cuối được lưu** thành tombstone trong thư mục state của node. Khi supervisor khởi động lại, node thoát ngay với cùng mã và không gọi CP.

| Exit | Tên (`sysexits.h`) | Khi nào | Mã wire | Supervisor | Dev-1 hiện tại | DevOps hiện tại |
|---:|---|---|---|---|---|---|
| 0 | `EX_OK` | dừng sạch: SIGTERM, drain xong, lệnh shutdown | — | không restart | không có (chạy tới khi bị kill) | không có |
| 64 | `EX_USAGE` | sai tham số CLI | — | không restart, báo lỗi | 2 | panic `expect` (101) |
| 65 | `EX_DATAERR` | CP từ chối enroll: token sai / hết hạn / đã dùng; node id không hợp lệ hoặc đã dùng (gồm id đã bị revoke) | `token_invalid`, `token_expired`, `token_used`, `node_id_invalid_or_taken` | không restart; cần token hoặc id mới | 78 | 4 |
| 76 | `EX_PROTOCOL` | version protocol không giao nhau với CP (#2), hoặc CP trả frame không hợp lệ | `version_unsupported`, `bad_frame` (mã của P10) | không restart tới khi nâng cấp | chưa có | 4 ("bad response") |
| 77 | `EX_NOPERM` | cert đã bị revoke: nhận `revoked` trên kết nối đang mở, hoặc alert TLS `certificate_revoked` | `revoked` | không restart; admin điều tra, enroll id mới | 77 (chỉ khi kết nối đang mở) | 3 (chỉ khi kết nối đang mở) |
| 78 | `EX_CONFIG` | cấu hình hoặc state cục bộ hỏng: thiếu / không đọc được CA hoặc địa chỉ CP; identity hỏng; không có identity cũng không có token; file key không phải 0600 | — | không restart | panic `expect("ca")` (101) | 5 |
| 70 | `EX_SOFTWARE` | lỗi nội bộ tự phát hiện được (invariant vỡ) | — | restart có backoff | — | — |
| 101 | (panic Rust) | panic không bắt | — | restart có backoff; đếm crash loop | `expect` | `unwrap` |
| không thoát | — | CP không tới được, mất mạng, timeout | `cp_unreachable` (health/log) | — | thoát 78 lúc enroll; kết nối lại mãi lúc chạy | panic 101 lúc enroll; kết nối lại mãi lúc chạy |

Ánh xạ sang supervisor:
- **`apps/supervisor`** (M2), khi chạy node làm process con: áp bảng trên trực tiếp. Restart có backoff cho 70, 101 và tín hiệu crash. Dừng và cảnh báo cho 64, 65, 76, 77, 78.
- **systemd** (node Linux): `Restart=on-failure` + `RestartPreventExitStatus=64 65 76 77 78`. Theo `systemd.service` (systemd 262, freedesktop.org, kiểm 2026-12-01), setting này "will prevent automatic service restarts, regardless of the restart setting configured with `Restart=`" và nhận mã số hoặc tên.
- **launchd:** `KeepAlive.SuccessfulExit` chỉ phân biệt 0 với khác 0. Không có tùy chọn theo từng mã. Nếu có nhiều key thì launchd OR chúng, và mặc định throttle 10 s (`man launchd.plist`, macOS 27.0, kiểm 2026-12-01). Vì vậy cần tombstone (nguyên tắc 5). Ứng viên khác là `KeepAlive.PathState` trỏ tới file `run.enabled`, node xoá file này khi vào trạng thái cuối; chưa thử.

**Chưa kiểm:**
- Alert `certificate_revoked` tới node đúng như khi đọc source.
- Tombstone và `PathState` dưới launchd.
- Linux/systemd.
- Hai bản P11 chưa áp hợp đồng.
- Mã wire dùng chung với `version_unsupported` / `bad_frame` của P10 cũng chưa áp.

Kiểm ở P11 lượt 2 (local) và `P11.remote` (M5).

## Evidence
Chưa có upstream check cho tonic/axum ở ADR này (UNKNOWN); dựa trên spec nội bộ. Phiên bản/license do M0-T04 ghi. P11 local: `docs/poc/results/P11.md` và mục "POC evidence / rủi ro" ở trên. Upstream đã kiểm ngày 2026-12-01: `sysexits.h` (macOS SDK), `man launchd.plist` (macOS 27.0), systemd.service (systemd 262), mã nguồn rustls 0.23.46.
