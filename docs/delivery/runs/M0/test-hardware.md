# M0-T04 — Test hardware và platform matrix cho M1 POC

Ngày kiểm: **2026-12-01**. Phần "Máy dev hiện có" lấy từ lệnh chạy thật trên máy này (`sw_vers`, `uname`, `sysctl`, `system_profiler`). Mục nào chưa kiểm được ghi `UNKNOWN`; hardware chưa có ghi `THIẾU`, **cần người dùng cung cấp**.

## 1. Máy dev hiện có (đã kiểm)

| Thuộc tính | Giá trị |
|---|---|
| Model | MacBook Pro, chip Apple M4, arm64 |
| RAM | 16 GB |
| Disk | 460 GiB, còn ~78 GiB trống |
| macOS | 27.0 (build 26A428) |
| Rust | rustc/cargo 1.94.1 (stable mới nhất 1.100.1, cần update) |
| Claude Code | 2.1.322 (mới nhất 2.1.333) |
| Codex CLI | 0.167.0 (mới nhất 0.172.0) |
| Công cụ khác | rustup 1.29.0, brew, docker (`/usr/local/bin/docker`, daemon chưa kiểm), ssh. Chưa có: `cargo-deny`, Apple `container`, tart, lima |
| Bàn phím/IME bật | Chỉ **U.S.**; ngôn ngữ hệ thống en-US. **Chưa bật IME Việt và Nhật** |
| Đăng nhập provider (Claude/Codex) | UNKNOWN (không kiểm để tránh chạm credential) |

## 2. Ma trận theo POC

| POC (critical *) | Cần gì | Hiện có | Trạng thái | Ghi chú |
|---|---|---|---|---|
| P01* Rune UI, IME VN/JP, resize, split, streaming | macOS native, **toolchain upstream Rune tại commit `71add23e` là Rust 1.99.1** (edition 2024); MSRV thực tế UNKNOWN, P01 kiểm; máy dev đang 1.94.1, Xcode command line tools/Metal GPU (Apple silicon có sẵn), bật Telex/VNI và Hiragana/Kana, màn hình ngoài hoặc đổi kích cỡ, nên cả màn Retina và non-Retina | Máy M4 + macOS 27.0 | **MỘT PHẦN** | IME chỉ cần thêm trong System Settings (không tốn tiền). Bàn phím vật lý JIS: UNKNOWN/THIẾU, không bắt buộc. Rune = anomalyco/rune (pre-release, xem version-candidates mục 2) |
| P02* Claude Code headless | Claude Code CLI + tài khoản test được cấp quyền | CLI có (2.1.322) | **UNKNOWN** | Tài khoản test và quyền dùng: cần người dùng |
| P03* Codex app-server | Codex CLI + tài khoản test | CLI có (0.167.0) | **UNKNOWN** | Cần người dùng cung cấp tài khoản |
| P04* 2 tài khoản mỗi provider | 2 account Claude + 2 account Codex (test, được phép) | Không biết | **THIẾU (cần người dùng)** | Lưu qua Vault, không in vào log |
| P05* Quota và billing | Account có gói subscription (test account do user cấp). Node headless theo thứ tự ADR-0013: (1) LaunchAgent trong user session đã đăng nhập, (2) disable provider OAuth cho node đó, (3) **API key chỉ khi user cấp ngân sách trước** (API key tính tiền theo API, trái policy A nếu tự áp dụng). Không dùng "headless chỉ API key" làm mặc định | UNKNOWN | **THIẾU (cần người dùng)** | Chi phí chưa được cấp phép: không chạy gọi tốn tiền khi chưa duyệt. Codex adapter dùng **method allowlist** theo bản đã pin (ADR-0013): mặc định từ chối mọi method ngoài allowlist, kể cả method mới/lạ chưa phân loại; chỉ nhóm đọc quota được phép. Hai ca side effect bị chặn rõ: consume earned reset và gửi nudge email cho workspace owner. Đọc quota, tiêu reset và gửi email là ba thao tác khác nhau; contract theo version xác nhận ở P03/P05 |
| P06 Parallel worktrees | git, repo mẫu | git có (kiểm lại ở M1) | OK, dự kiến | Repo hiện chưa là git repo (`Is a git repository: false`) |
| P07 Handoff cross-provider/node | P02+P03, 2 node | như P02/P03/P11 | Phụ thuộc | |
| P08* OS sandbox + gateway | macOS có `sandbox-exec`, tài khoản Slack test/mock, kiểm chặn curl/subprocess/browser | `sandbox-exec` có (DEPRECATED) | **MỘT PHẦN** | Slack: dùng mock, không gửi thật. Nên có máy/user macOS riêng để thử deny cross-project mà không rủi ro dữ liệu: THIẾU |
| P09 PTY native | Terminal TUI mẫu (vim, htop, claude), Unicode | Có | OK, dự kiến | |
| P10* Daemon IPC và remote | Chạy daemon local, reconnect; remote cần 1 máy thứ hai hoặc loopback | 1 máy | **MỘT PHẦN** | Loopback đủ cho bản đầu; remote thật cần máy thứ hai |
| P11* 2 Mac Mini node | **2 Mac Mini** Apple silicon, cùng LAN, SSH, macOS đã cập nhật; tuỳ chọn 1 switch/Ethernet | **0 Mac Mini xác nhận** | **THIẾU (cần người dùng)** | Cần: model/chip/RAM, macOS version, địa chỉ mạng, tài khoản SSH, quyền enroll. Tối thiểu có thể dùng MacBook này làm node 1, nhưng vẫn cần ≥1 Mac Mini nữa và tốt nhất là 2 để đúng đặc tả |
| P12* Partition/crash | P11 + cách cắt mạng (tắt Wi-Fi/Ethernet hoặc `pfctl`), cắt nguồn giả lập bằng kill -9 | Như P11 | **THIẾU (theo P11)** | Có thể mô phỏng partition bằng `pfctl` trên máy test, cần quyền admin |
| P13 Plugin runtime | Máy dev | Có | OK, dự kiến | |
| P14 Vault + SQLite | Máy dev, Keychain | Có | OK, dự kiến | Keychain không đầu (headless) cần kiểm ở Mac Mini: UNKNOWN |
| P15 Resource lifecycle | Đo RAM/CPU, thời gian dài | M4 16 GB | OK, dự kiến | 16 GB có thể chật khi chạy nhiều worker cùng lúc; chưa đo |
| P16 Browser/UI automation | Chrome/Edge/Brave, profile riêng, quyền Accessibility + Screen Recording | UNKNOWN | UNKNOWN | Quyền macOS phải được người dùng bật thủ công |

## 3. Ma trận OS / kiến trúc / CI

| Mục | Giá trị cần | Hiện có | Trạng thái |
|---|---|---|---|
| macOS tối thiểu hỗ trợ | **UNKNOWN** (Rune dev bundle ghi macOS 13.0+, chưa chốt cho Emza) | Chỉ 27.0 | THIẾU: ít nhất 1 macOS cũ hơn (đề xuất N-1) để kiểm tương thích, chưa chốt |
| Kiến trúc | arm64; x86_64 chưa có yêu cầu | arm64 | OK; Intel: UNKNOWN yêu cầu |
| Linux headless (`testing-ci.md` có job Linux) | 1 runner Linux, hoặc Docker | Docker có (daemon chưa kiểm) | UNKNOWN |
| CI macOS runner | GitHub Actions macOS hoặc self-hosted | UNKNOWN | UNKNOWN. Chi phí runner chưa được cấp phép: không tạo |
| Quyết định deploy/lưu trữ của Emza | SQLite và PostgreSQL theo mô hình triển khai: **proposed** tại [ADR-0005](../../../adr/ADR-0005-sqlite-vs-postgresql-deployment.md) (chặn M2 chỉ cần P14; `.remote` cần P11/P12 trước M5). Chưa có quyết định deploy nào được chốt cho Emza | Docker có (daemon chưa kiểm) | Không ảnh hưởng ma trận POC desktop. Lưu ý: quyết định Docker Compose (web, worker, Caddy, PostgreSQL) ngày 2026-11-24 thuộc **pm-cookpit**, không áp dụng cho Emza |

## 4. Hardware/đầu vào còn thiếu — cần người dùng cung cấp

1. **2 Mac Mini** (P11/P12, critical): model, chip, RAM, macOS, mạng, SSH, quyền.
2. **Tài khoản test** Claude Code ×2 và Codex ×2 + xác nhận phạm vi/chi phí được phép (P02–P05, critical).
3. ~~Xác nhận "Rune"~~ **Đã xong 2026-12-01**: anomalyco/rune. Còn UNKNOWN cho P01/P16: IME Telex/VNI/Nhật, docking, multi-window giới hạn, VoiceOver, terminal widget (xem version-candidates).
4. Bật **IME Việt và Nhật** trên máy dev (người dùng hoặc em làm khi được phép; thay đổi cài đặt hệ thống).
5. Máy/macOS thứ hai cũ hơn để kiểm tương thích (khuyến nghị, chưa bắt buộc).
6. Quyết định chi phí cho CI macOS runner (nếu dùng).
