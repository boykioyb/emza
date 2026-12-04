# ADR-0003: OS sandbox, headless keychain và browser trên macOS/Linux

- **Status:** proposed · needs-POC — trước M3: `P04.real`, `P08`, `P16`; phần remote (`ADR-0003.remote`) trước M5: `P11.remote` (node evidence theo `dependency-graph.md` §2.4)
- **Owner:** Security · Đồng review: TL
- **Nguồn:** decisions.md (open ADR #3), R11, `docs/architecture/security.md`, `cluster.md`, `security-observability.md`
- **Ngày:** 2026-12-01 (M0-T02)
- **Gate:** đóng trước M3 (chạy provider thật trên máy user), cần kết quả thật của `P04.real`, `P08`, `P16`. Lần chạy `P04` ở M1 chỉ dùng secret test của Emza, chưa login account provider nên chưa đủ. Cũng chặn M6 (terminal, MCP gateway). `ADR-0003.remote` đóng trước M5 bằng `P11.remote` (2 Mac Mini thật). `BLOCKED-USER` và `PROVISIONAL-mock` không đóng ADR (graph §2.1, F10)

## Context
Tool gateway một mình không đủ: phải có OS isolation (filesystem/network/env/process identity) và credential broker. Nếu isolation không khả dụng thì **tắt capability nhạy cảm**, không tuyên bố có sandbox. Node chạy headless (launchd/systemd) nhưng provider CLI cần keychain/OAuth và có thể cần browser profile.

Sự thật upstream (đọc tài liệu, chưa kiểm thực tế):
- Sandbox của Claude Code dùng Seatbelt trên macOS, `bubblewrap` + `socat` trên Linux/WSL2; chỉ áp cho lệnh Bash/PowerShell/Monitor và process con; network đi qua proxy kiểm domain. Có "unsandboxed retry escape hatch" (Claude có thể xin chạy lệnh ngoài sandbox) và mod chạy không sandbox. → Sandbox của provider **không phải** biên bảo mật của Emza, chỉ là lớp phòng thủ thêm.
- Codex có subcommand `codex sandbox` và method `permissionProfile/list`; ngữ nghĩa cụ thể **UNKNOWN**.
- Rune `Credentials::system()` dùng Keychain macOS / Secret Service Linux; chạy headless thì Rune chuyển sang store in-memory (chỉ áp cho UI app, không áp cho node).
- `sandbox-exec` (Seatbelt) **DEPRECATED** theo `man sandbox-exec`, nhưng trên macOS 27.0 build 26A428 vẫn chạy được profile `(deny default)` khi profile có đủ quyền nền cho dyld (xem mục "POC evidence / rủi ro"). Còn chạy được qua các bản macOS sau hay không: **UNKNOWN**.
- Keychain truy cập được từ LaunchDaemon (không có user session) hay không: **UNKNOWN** → P04/P11.

## Alternatives
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Dựa vào sandbox có sẵn của provider | Không tốn công | Có escape hatch; khác nhau giữa provider; không bao plugin/MCP/browser |
| B | Emza bọc mỗi worker process: Seatbelt profile (macOS) / bubblewrap+seccomp hoặc Landlock (Linux), network qua egress proxy của Emza, env allowlist, credential broker | Biên thống nhất, provider-agnostic, áp được cho plugin | Phải tự viết/kiểm profile; Seatbelt có thể thiếu tài liệu |
| C | Tách macOS user riêng cho worker/account + ACL filesystem | Cô lập keychain và file mạnh | Vận hành phức tạp; cần quyền admin khi setup |
| D | VM/container mỗi worker (Apple Virtualization/Lima, Docker trên Linux) | Cô lập mạnh nhất | Nặng RAM/khởi động; keychain/GUI browser khó; chi phí |
| E | Tắt capability khi không cô lập được | Luôn an toàn | Giảm tính năng |

## Trade-offs
B là mặc định hợp lý cho MVP: một biên duy nhất, đo được trong P08. C bổ sung khi P04 cho thấy keychain dùng chung giữa account. D để dành cho workload không tin cậy cao (post-MVP). E luôn là fallback bắt buộc.

## Decision dự kiến
1. **B** là biên chính, **E** là fallback bắt buộc; A chỉ là defense-in-depth. C bật khi P04 chứng minh cần.
2. Network của worker chỉ ra qua egress gateway của Emza (allowlist theo policy); lệnh `curl`, subprocess, MCP trực tiếp phải bị chặn bởi OS, không chỉ bởi blacklist lệnh.
3. Secret chỉ inject qua credential broker cho đúng tool được authorize; không qua argv/log/context.
4. Node cần keychain/browser chạy dạng LaunchAgent trong user session đã login (không LaunchDaemon) cho tới khi P04/P11 chứng minh khác; ghi rõ yêu cầu "máy phải có user login" trong tài liệu deploy.
5. Browser: profile riêng theo account/project, điều khiển qua CDP/WebDriver; không tái dùng profile cá nhân; khả năng headless ghi theo P16.

## Consequences
Cần thư viện/binding sandbox cho từng OS (ứng viên do M0-T04 ghi, chưa pin). Threat model (M0-T03) map các threat shell bypass, symlink, MCP trực tiếp vào P08. Capability matrix UI phải hiển thị "sandbox: verified / unavailable" theo node.

## POC để đóng
- **P08**: từ trong worker sandbox, thử gửi Slack qua MCP, `curl`, subprocess, browser; đọc file project khác/secret → tất cả phải bị chặn; ghi bypass nếu có.
- **P04.real** (cần `USER-accounts-spend`): keychain/OAuth của hai account provider không lẫn; headless login. `P04` ở M1 chỉ kiểm Keychain/LaunchAgent với secret test của Emza.
- **P11.remote** (cần `USER-hardware-p11`): node chạy launchd/systemd trên Mac Mini thật, xác định yêu cầu user session. *Thuộc `ADR-0003.remote`: chỉ chặn M5, không chặn M3. `P11` local (1 máy) ở M1 không phải evidence của ADR này.*
- **P16**: browser profile riêng, giới hạn headless.

## POC evidence / rủi ro (M1, cập nhật 2026-12-01)
Status giữ **proposed · needs-POC**. Phần dưới là bằng chứng và đề xuất, chưa đổi Decision dự kiến; PO chốt các mục ở cuối.

### Finding P08 (Security, `docs/poc/results/P08.md` mục "Kết luận chung", mục 0, "Chưa kiểm chứng")
Trên MacBook Pro M4, macOS 27.0 build 26A428, mọi profile `sandbox-exec` mở đầu bằng `(deny default)` mà P08 thử đều abort `SIGABRT` (exit 134), kể cả `/bin/echo`. Chỉ dạng `(allow default)` + `(deny …)` chạy được. Ở dạng đó, network, subprocess và đọc file ngoài project đều bị chặn; MCP bị chặn ở gateway ứng dụng. P08 kết luận default-deny toàn diện bằng `sandbox-exec` không khả thi trên build này. Mục browser whitelist BLOCKED, audit có cấu trúc PARTIAL.

### TL kiểm lại (TL, 2026-12-01 ~14:50 +07, cùng máy và build, thư mục scratch trong `/private/tmp`, không đổi cấu hình máy)
**Không tái lập được kết luận "không khả thi".** Exit 134 xảy ra vì profile chặn đọc chính inode gốc `/`: dyld cần đọc `/` trước khi exec, bị chặn nên process chết trước `main`. Chỉ cần thêm `(allow file-read* (literal "/"))` vào `poc/P08-sandbox/profiles/deny-default.sb` là exit 0.

| Ca | Profile / lệnh | Exit | Ý nghĩa |
|---|---|---:|---|
| Q1 | `deny-default.sb` của P08, giữ nguyên, chạy `/bin/echo` | 134 | Tái lập đúng finding |
| Q2 | `deny-default.sb` + `(literal "/")` | 0 | Nguyên nhân gốc |
| M3 / M1 | `(deny default)` + read `/usr/lib`, `/System`, `/bin/echo`; không có / có `(literal "/")` | 134 / 0 | Bisect |
| N2 | Profile hẹp bên dưới, `cat` file trong thư mục được phép | 0 | Đối chứng dương |
| N3 | `cat` file ngoài thư mục được phép | 1 | "Operation not permitted" |
| N4 | `curl https://example.com` | 6 | Không resolve được. Đối chứng `(allow default)`: `http_code=200`, exit 0 |
| N5 | exec `/usr/bin/whoami` (ngoài exec allowlist) | 71 | `execvp() … Operation not permitted` |
| N5b | `bash` (được phép) spawn `whoami` | con 126 | Subprocess ngoài allowlist bị chặn |
| N6 | Ghi file vào thư mục chỉ cho đọc | 1 | Write mặc định bị chặn |
| N1 | `echo` lặp 3 lần | 0, 0, 0 | Không flaky |
| C1–C3 | `codex sandbox -- …` (Codex CLI 0.167.0; policy Codex mở đầu `(deny default)`): echo / curl / ghi `/Users/Shared` | 0 / 6 / 1 | Sandbox default-deny của provider chạy được trên build này |

Profile hẹp đã dùng; `S` = realpath thư mục scratch. Seatbelt so khớp đường dẫn thật nên `/tmp` phải viết thành `/private/tmp`. Lệnh: `sandbox-exec -f narrow-deny-default.sb /bin/cat "$S/allowed/a.txt"`.
```scheme
(version 1)(deny default)
(allow process-exec (literal "/bin/cat") (literal "/bin/echo") (literal "/bin/bash") (literal "/usr/bin/curl"))
(allow process-fork)(allow sysctl-read)(allow file-read-metadata)
(allow file-read* (literal "/") (subpath "/usr/lib") (subpath "/System") (subpath "/private/etc/ssl")
  (literal "/bin/cat") (literal "/bin/echo") (literal "/bin/bash") (literal "/usr/bin/curl")
  (literal "/dev/null") (subpath "<S>/allowed"))
(allow file-write-data (literal "/dev/null"))
```

Upstream ghi nhận cùng nguyên nhân (kiểm 2026-12-01):
- `anthropics/sandbox-runtime` là sandbox runtime viết cho Claude Code (repo cũ `anthropic-experimental/sandbox-runtime` chuyển hướng về đây). File `src/sandbox/macos-sandbox-utils.ts` ở commit `3a2954dc8a` (2026-10-16):
  - profile mở đầu bằng `(deny default (with message …))`;
  - comment ghi: chặn inode gốc thì "dyld aborts before exec", nên luôn re-allow `(literal "/")` (PR #190 "fix: allow filesystem root traversal when denyRead includes '/'").
  - README: read mặc định cho phép rồi deny vùng nhạy cảm; write và network mặc định deny.
  - https://github.com/anthropics/sandbox-runtime/blob/main/src/sandbox/macos-sandbox-utils.ts
- `openai/codex`, file `codex-rs/sandboxing/src/seatbelt_base_policy.sbpl` (commit gần nhất `696b4502df`, 2026-08-21): `(deny default)` "start with closed-by-default", dựa trên policy sandbox của Chromium. `seatbelt.rs` cố định đường dẫn `/usr/bin/sandbox-exec`. https://github.com/openai/codex/blob/main/codex-rs/sandboxing/src/seatbelt_base_policy.sbpl

### Hệ quả với mô hình default-deny
1. **Exec, write, network** chạy default-deny bằng Seatbelt được trên build này. Phương án B vẫn là ứng viên. Riêng **IPC/mach**: profile hẹp không cấp `mach-lookup`, nhưng chưa có ca test chặn IPC riêng, nên chưa kiểm.
2. **Read khó thu hẹp.** Process cần đọc `/`, dylib, dyld cache trong `/System` (gồm cryptex `/System/Volumes/Preboot/Cryptexes`) và file cấu hình (ví dụ `/private/etc/ssl` cho curl/libressl). Cả hai upstream đều chọn "read rộng + deny vùng bí mật" (srt) hoặc readable roots (Codex). Emza phải chọn giữa:
   - read allowlist hẹp: an toàn hơn, nhưng dễ vỡ khi CLI provider cần thêm file;
   - read rộng trừ deny-list: deny-list bắt buộc gồm thư mục dữ liệu và DB của Emza, project khác, `~/.ssh`, file keychain.

   Chốt ở P08 lượt 2 bằng CLI provider thật.
3. **Rủi ro còn lại.** `sandbox-exec` và SBPL đã deprecated và không có tài liệu chính thức; `man sandbox-exec` khuyên chuyển sang App Sandbox. Một bản macOS sau có thể đổi hành vi.
   - Biện pháp: smoke test default-deny (các ca N1–N6) chạy khi node khởi động và mỗi lần đổi bản macOS.
   - Fail → capability sandbox = `unavailable`, tắt capability nhạy cảm (E). **Không tự rơi về `(allow default)`.**
4. **Gotcha cho sandbox adapter:**
   - đường dẫn trong profile phải là realpath;
   - deny `/` thì dyld chết;
   - denial không in ra stderr có cấu trúc (P08 §0). Audit cần `(with message …)` kèm đọc unified log; đây là điểm PARTIAL của P08.

### Phương án thay thế trên macOS (nguồn kiểm 2026-12-01; trừ B1/B2, chưa phương án nào chạy thử)
| # | Phương án | Phù hợp với worker Emza | Chi phí / rủi ro | Nguồn |
|---|---|---|---|---|
| B1 | Seatbelt `(deny default)` với baseline đúng (đề xuất) | Có, đã chạy trên 26A428 (bảng trên) | Deprecated, SBPL không tài liệu; cần smoke test theo bản OS | TL re-run ở trên; srt; Codex |
| B2 | Seatbelt `(allow default)` + deny-list (dạng P08 dùng) | Có | Default-permit: thiếu một rule là lọt; trái least-privilege của threat model. Chỉ dùng làm chế độ suy giảm có ghi residual risk; khi đó không được gọi là sandbox default-deny | `P08.md` |
| F | App Sandbox: entitlement `com.apple.security.app-sandbox`; helper/child kế thừa qua `com.apple.security.inherit` | Hợp cho tiến trình Emza.app khi phân phối. Không hợp cho policy động theo project/worker: entitlement cố định lúc ký, không allowlist domain. CLI provider chạy được trong sandbox kế thừa hay không: **UNKNOWN** | Cần ký code và provisioning; `com.apple.security.get-task-allow` xung đột với `inherit` | https://developer.apple.com/documentation/security/app-sandbox · https://developer.apple.com/documentation/xcode/embedding-a-helper-tool-in-a-sandboxed-app · `man sandbox-exec` |
| G | Endpoint Security (AUTH event cho exec/open) | Chặn exec/open theo policy, toàn hệ thống | Entitlement `com.apple.developer.endpoint-security.client` phải xin Apple; user cấp Full Disk Access (TCC); cần system extension; không bao network | https://developer.apple.com/documentation/endpointsecurity · https://developer.apple.com/documentation/endpointsecurity/es_new_client(_:_:) |
| H | Network Extension content filter | Lọc egress theo nội dung/domain, bổ sung cho egress gateway | Entitlement, system extension, user duyệt | https://developer.apple.com/documentation/networkextension/content-filter-providers |
| D′ | VM/container: Apple `container` 1.7.1 (2026-11-06) chạy Linux container dạng VM nhẹ; cần Apple silicon và macOS 26+. Máy dev đáp ứng, **chưa cài, chưa thử** | Cô lập mạnh nhất | Guest Linux: không có keychain hay browser macOS; tốn RAM; CLI provider phải chạy trong Linux | https://github.com/apple/container (README "Requirements") |
| GW | Gateway ứng dụng + audit (P08 mục 1 PASS) | Luôn bắt buộc; **không** thay được OS isolation | — | `P08.md` mục 1 |

### Đề xuất để PO chốt (không tự đổi quyết định)
1. **Phân loại lại finding P08:** đổi "default-deny không khả thi" thành "profile P08 thiếu quyền nền; default-deny khả thi trên 26A428 (TL re-run)". Security chạy lại P08 §0 và mục 2–4 dưới `(deny default)` với baseline đúng, rồi cập nhật `P08.md` (file của Security). Mặc định: làm.
2. **Giữ B (= B1) làm biên chính, E là fallback bắt buộc, B2 không làm mặc định.** Nếu một bản macOS làm B1 hỏng thì dùng E cho tới khi có ADR mới. B2 chỉ bật khi user duyệt residual risk.
3. **F, G, H, D′:**
   - F (App Sandbox) đưa vào ADR đóng gói/phân phối sau, không thay B cho worker.
   - G/H để post-MVP.
   - D′ để dành cho workload không tin cậy, giống Trade-offs ở trên, và cần POC riêng.
4. **Smoke test default-deny** là test bắt buộc của sandbox adapter, và chạy lúc node khởi động.

Còn chặn việc đóng ADR này: browser whitelist (P08 mục 5 / P16), audit có cấu trúc, read policy với CLI provider thật, `P04.real`, `P16`. Linux (bubblewrap/seccomp/Landlock) chưa kiểm.

## Evidence (kiểm 2026-12-01)
- https://code.claude.com/docs/en/sandboxing.md — Seatbelt (macOS), bubblewrap/socat (Linux), phạm vi áp dụng, escape hatch, mod không sandbox.
- Local `codex --help` (0.167.0) — subcommand `sandbox`; schema app-server có `permissionProfile/list`.
- https://github.com/anomalyco/rune/blob/dev/crates/rune/README.md — mục "Keeping secrets".
