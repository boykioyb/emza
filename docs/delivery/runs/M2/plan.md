# M2 — Platform foundation, run 1: lát cắt dọc UI trên mock provider — plan
Owner: PO, TL: TL. Bắt đầu: 2026-12-01. Status: **IN PROGRESS**; skeleton M2-T01 đã xong.
Cơ sở: [ADR-0016](../../../adr/ADR-0016-delivery-priority-exception-ui-slice.md) (proposed), STATUS.md mục "2026-12-01 15:50 — Quyết định của owner".

## Mục tiêu
Có một lát cắt dọc chạy được trên máy dev, không cần provider thật hay credential:

```
emza-desktop (Rune: S1 shell, S2 sidebar, S3 chat, S4 composer, S5 inspector, S6 banner)
   │  emza-client (cursor/gap/reconnect)          ← chỉ protocol (F5, F6)
   │  JSON lines qua UDS, frame 64 KiB (P10)
emza-server (daemon)
   ├─ transport ──► application ports ◄── runtime (RunState, run service)
   ├─ storage (SQLite, migration, P14)  ◄─┘
   └─ plugin-host ── stdio SDK ──► emza-providers-mock (replay fixture P02/P03)
```

Người dùng tạo group/thread, gửi tin, thấy bot stream trả lời, bấm Dừng, đóng rồi mở lại UI vẫn thấy run đúng trạng thái. Mọi số liệu chưa có (usage, resume, steer) hiện `Unknown` hoặc ẩn đi.

## Phạm vi
- **Trong:**
  - M2-01 Rust workspace, M2-01a xtask, M2-01b CI local.
  - Phần cần cho lát cắt của M2-02 domain, M2-03 SQLite migrations, M2-04 event append/replay theo run, M2-05 daemon (không có supervisor), M2-09 mock provider.
  - Kéo từ M3 lên theo ADR-0016: M3-01 native shell, M3-05 group/thread/chat/composer, M3-06 streaming + interrupt + inspector tối giản.
  - Tất cả chạy trên mock.
- **Ngoài (non-goals của run này):**
  - Provider thật, account, onboarding (M3-02/03), resume thật.
  - Settings schema (M2-06), vault ACL (M2-07), package registry (M2-08).
  - Supervisor, tonic/gRPC (ADR-0004 còn mở), remote/cluster.
  - Mã hóa DB at-rest (ADR-0010), FTS, terminal/workbench.
  - Tab Tasks/Changes/Artifacts, team/multi-bot, docking/multi-window (`slice-1-screens.md` §0).
  - Remote CI và push.
  - Những phần nền M2 khác chỉ làm khi một task của lát cắt thật sự cần, và phải ghi lại trong break-task.

## Nguồn
- UI: `docs/ui/slice-1-screens.md` của Design (S1–S6, acceptance S1-1…S6-3, A-IME-1…4, §8 Unknown, §9 hợp đồng, §10 handoff). Thêm `docs/ui/workspace.md` (token) và `docs/ui/composer-workbench.md`. Design đang làm flow song song; khi spec đổi thì task UI đọc lại, không chờ.
- Kiến trúc: `docs/engineering/*` (layout, rules, conventions), `docs/architecture/dependency-graph.md` §1.3–1.5, ADR-0014, ADR-0015.
- POC dùng lại (chỉ đọc và chép có chọn lọc, không import crate POC theo ADR-0015 #3):
  - P02/P03: fixture stream-json và JSONL.
  - P10: framing và replay cursor.
  - P14: `open`/`migrate_to` rusqlite `=0.43.0`.
  - P01: cách dùng Rune `Runtime` headless.

## Gate chặn (ADR-0016 #3)
1. `scripts/ci-local.sh` exit 0, gồm:
   - fmt, check, `clippy -D warnings`, test, doctest;
   - `cargo xtask check-architecture` exit 0, và self-test inject cạnh cấm phải exit 1;
   - check-graph exit 0, và self-test phải exit 1.
2. Task có test cho acceptance của chính nó. Test UI dùng Rune `Runtime` headless (find/press/frame).
3. Không có finding Major bảo mật đang mở chạm tính năng (ADR-0016 #4). Task nào mở mạng, chạy CLI thật hay đụng credential đều phải qua Security trước.
4. **A-IME (M2-T00) là gate cho composer:** fail thì dừng M2-T13 và ghi ADR theo ADR-0001. Không đổi stack.

**Không chặn:** review QA (Dev-6, Dev-5) chạy sau và ra task mới; review TL ở mức Minor/Nit.

## Exit run này (khác exit gate M2, vẫn giữ nguyên)
- Mọi task trong break-task ở trạng thái DONE kèm evidence, hoặc BLOCKED có lý do.
- Có kịch bản E2E (M2-T16) chạy được bằng một lệnh trên máy dev, log đã redact.
- test-checklist cập nhật đủ; review.md có review TL và review QA sau (không chặn).
- STATUS.md ghi lệnh, exit code, file thay đổi, blocker.

## Rủi ro
| Rủi ro | Ảnh hưởng | Giảm thiểu |
|---|---|---|
| Rune IME (Telex/VNI/Hiragana) chưa kiểm tay (P01 BLOCKED) | Composer không dùng được cho người Việt/Nhật | M2-T00 chạy đầu tiên. Nếu fail: ghi ADR, đề xuất phương án, không âm thầm đổi web stack |
| Hợp đồng provider đổi sau P04/P05 | Làm lại plugin-host/runtime | UI chỉ biết `emza-protocol`; capability tri-state; mock đi qua SDK contract |
| Không còn review chặn | Lỗi logic lọt | Test acceptance bắt buộc theo task; QA review sau trong vòng 1 ngày |
| Rune là git dependency | Build hỏng khi upstream đổi | Pin rev + 9 patch (ADR-0015 #6), `Cargo.lock`, build `--offline --locked` |
| Hai bot sửa cùng crate | Ghi đè, như sự cố P07 | Mỗi task sở hữu một crate hoặc module; `ls` trước khi tạo file; đổi crate của người khác phải báo trước |

## T24 → kế hoạch migrate sang Rune kit (T25–T31), 2026-12-02
Cơ sở: owner chốt 2026-12-02 "dùng toàn bộ bộ kit Rune" (PO giao T24); [ADR-0017](../../../adr/ADR-0017-rune-kit-ui-foundation.md); [catalog](../../../ui/rune-kit-catalog.md); [gap audit](../../../ui/rune-kit-gap-audit.md) (38 dòng, 11 GAP, baseline guard 26 dòng / 12 file).

**Nguyên tắc chung cho mọi lát:**
- Một lát gồm một màn. Lát nào gỡ pattern thì hạ baseline `kit-baseline` của chính file đó trong cùng diff (guard `check-ui-kit` fail `STALE` nếu quên hạ, fail `NEW` nếu thêm pattern mới). Dòng gap audit của lát chuyển "Hiện tại" sang "Kit" hoặc ghi `GAP-NN`.
- Không đổi hành vi đã có test: phím tắt (⌘K, ⌘N, ⌘,, ⌘⇧I, Esc, Enter), IME T13 (`A-IME`), đèn giao thông T20-fix (`tests_lights.rs`), `live_source`, `safe_error`, Unknown. Test cũ nào phải đổi assert thì ghi lý do trong review.md.
- Không hex/px mới trong view; token lấy từ `Theme`/`Kit`.
- Evidence: `docs/delivery/runs/M2/evidence/T2x-<tên>/` gồm `ci-local.log` và `dev-desktop-check.log` (exit 0), snap @2x light/dark/HC bằng cùng cờ trong `evidence/T24-rune-kit-foundation/scripts/snap.sh`, ảnh ghép [hiện tại | sau | mẫu kit] dựng bằng `AFTER=<snap sau> evidence/T24-rune-kit-foundation/scripts/compose.sh T2x`. Bản "hiện tại" và mẫu kit đã có sẵn ở `evidence/T24-rune-kit-foundation/composites/`.

**Lát và thứ tự:**

```
T24 (nền: ADR-0017, catalog, gap audit, guard)  ✔
 ├─ T25 shell/sidebar/header ── TL ── POC SplitView + GAP-09 trước; S2-3 chốt với Design/BA-1
 ├─ T26 chat + composer ─────── TL ── bật feature markdown; gate IME
 ├─ T27 inspector ───────────── Dev-7 ┐
 ├─ T28 ⌘K palette ──────────── Dev-8    ├ tuần tự T25 → T26 → T27…T30 → T31 (owner 2026-12-02);
 ├─ T29 settings ────────────── Dev-8    │ bảng ranh giới file chỉ để tránh đụng nhau
 └─ T30 banner/toast/status ─── Dev-7 ┘
T31 dọn design-system + gallery ─ Dev-7, Design duyệt hình ── sau T25–T30
```

| Lát | Màn | Gap audit | Effort | Owner đề xuất | Song song | Ranh giới file |
|---|---|---|---|---|---|---|
| T25 | Shell, sidebar, header | #1–13 | L | TL | Không (đụng khung chung, traffic lights) · **SUBMITTED 2026-12-02** (hoàn tất sau lô 2 của parent: header 48 pt, gate chạy lại) | `apps/desktop/src/shell/{view,header,layout,mod}.rs` trừ phần của T28/T30, `sidebar/view.rs`, DS `tab_bar.rs`, `breadcrumb.rs`, `thread_row.rs`, `avatar.rs` |
| T26 | Chat, composer | #14–24 | L | TL | Không, tuần tự sau T25 · **SUBMITTED 2026-12-02** | `apps/desktop/src/chat/*`, DS `composer_frame.rs`, `stream_text.rs`, `message_bubble.rs`, `run_footer.rs`, `unknown.rs`; `Cargo.toml` (feature `markdown`) |
| T27 | Inspector | #25–27 | M | Dev-7 | Không, tuần tự sau T26 · **SUBMITTED 2026-12-02** | `apps/desktop/src/inspector/*`, DS `inspector_tab.rs` (xoá) |
| T28 | ⌘K palette | #28–30 | M | Dev-8 | Không, tuần tự sau T27 (tách `shell/palette.rs`) · **SUBMITTED 2026-12-02** | `apps/desktop/src/shell/palette.rs` (mới); trong `shell/view.rs` chỉ sửa 2 chỗ gọi (`body.child(palette(..))` và đẩy overlay vào `layer`), báo TL trước |
| T29 | Settings | #31–32 | S | Dev-8 | Không, tuần tự sau T28 · **SUBMITTED 2026-12-02** | `apps/desktop/src/shell/settings.rs` |
| T30 | Banner, status bar, toast | #33–36 | M | Dev-7 | Không, tuần tự sau T29 · **SUBMITTED 2026-12-02** | `apps/desktop/src/banner/*`, DS `connection_banner.rs`, `status_bar.rs`; mount `ToastRegion` vào `layer` trong `shell/view.rs` (một dòng, báo TL trước) |
| T31 | Dọn DS + gallery | #37–38, rà lại #18/#23 | S | Dev-7 (code), Design (duyệt hình) | Sau T25–T30 · **SUBMITTED 2026-12-02** (chờ owner xem ảnh) | `crates/design-system/src/{components/*,gallery.rs,lib.rs}`, gap audit, baseline về 0 |

**Exit kế hoạch migrate:** khối `kit-baseline` rỗng; mọi dòng còn tự vẽ mang `// kit-gap: GAP-NN`; gap audit không còn dòng "Tự vẽ" hay "Lai" thiếu GAP; ảnh ghép đủ 6 lát; owner xem ảnh ghép và chấp nhận.

**Rủi ro riêng của kế hoạch:**

| Rủi ro | Lát | Giảm thiểu |
|---|---|---|
| `SplitView` không có drawer bấm mở hay inspector nổi (`GAP-09`), có thể lệch traffic lights | T25 | POC 0,5 ngày trên nhánh làm việc trước khi gỡ: dựng `SplitView` + `titlebar_inset` + `sidebar_peek`, chạy `tests_lights.rs` và snap 540/900/1440. POC fail thì giữ drawer/inspector nổi tự vẽ với `// kit-gap: GAP-09`, phần còn lại vẫn chuyển kit |
| Mô hình phím `Sidebar` của kit (một Tab stop + mũi tên) khác S2-3 hiện tại (nhiều Tab stop) | T25 | Design/BA-1 chốt lại S2-3 trước khi code; mặc định theo kit nếu không có phản hồi trong ngày, ghi vào review |
| `TextArea::plain` chưa có test preedit/candidate | T26 | Giữ test A-IME hiện có; thêm test commit Telex/VNI qua `Runtime`; kiểm tay IME là việc của owner/Dev-6 (như T00) |
| `rune-highlights` tăng thời gian build (chưa đo) | T26 | Đo `cargo build -p emza-desktop` trước/sau, ghi vào evidence; `markdown` của kit bắt buộc kéo `syntax` (`markdown = ["syntax", "dep:pulldown-cmark"]`), nên không tách được; build chậm quá mức chấp nhận thì ghi số đo và để PO quyết hoãn `Markdown` |
| Nhãn a11y cố định tiếng Anh trong kit (`GAP-07`) | Mọi lát | Ghi đề xuất upstream; không vá source vendored |
| Hai người cùng sửa `shell/view.rs` | T25, T28, T30 | Ranh giới ở bảng trên; T28/T30 chỉ đụng điểm gọi đã ghi và báo TL trước |

**Non-goals của kế hoạch:** lên rev Rune; bật `mermaid`/`math`; màn mới (Tasks/Changes/Artifacts); đổi hợp đồng protocol; kiểm tay macOS thật/VoiceOver (vẫn cần owner).

## Việc còn lại của M2 (rà ngày 2026-12-02, sau T24)
Nguồn: `break-task.md`, `test-checklist.md`, `review.md`, STATUS.md, `docs/delivery/milestones.md`, `docs/delivery/backlog.md`. Rà trên tài liệu, chỉ kiểm code ở những chỗ có ghi chú. Run 1 chưa đủ điều kiện đóng (mục "Exit run này"): phần lớn task mới ở mức SUBMITTED, chưa ai chuyển sang DONE.

### 1. Migrate sang kit Rune
Chạy tuần tự T25 → T26 → T27…T30 → T31, xem mục "T24 → kế hoạch migrate" ở trên. **T25–T31 SUBMITTED (2026-12-02)**, baseline 26 → 13 → 10 → 8 → 4 → 3 → 2 → 0 dòng; **khối `kit-baseline` rỗng** (T31); chờ owner xem ảnh ghép và chấp nhận. Exit: khối `kit-baseline` rỗng (đã đạt ở T31).

### 1b. Bố cục group feed (Lô 12, T32)
Owner chốt 2026-12-02: bỏ sidebar dạng cây, đổi sang group feed. **T32 SUBMITTED trên `m2/feed`** (làn UI), phụ thuộc hợp đồng 10 đã vào `m2/integration`; chưa gộp. Dòng task ở `break-task.md`, thiết kế và evidence ở `evidence/group-feed-ui/`. `m2/threads` (cây thread, WIP `887b0d6`) bị thay: không gộp, mục "Đã lấy" ghi những gì dùng lại.

### 2. Acceptance chưa đủ
| Việc | Task | Owner | Ghi chú |
|---|---|---|---|
| Đóng rồi mở lại UI phải thấy lại lịch sử và trạng thái run | T16, T16c | Dev-7 (T16c) | Luồng chính của run 1 (mục "Mục tiêu"). **Chờ parent duyệt đổi wire + migration v2** (đã gửi 2026-12-02): hiện runtime không lưu text user và không có lệnh liệt kê run của thread |
| ~~E2E: interrupt giữa run, client phục hồi sau khi daemon khởi động lại, DB bền qua restart~~ | T16b | Dev-4 | **Xong (A2, 2026-12-02)**: `e2e-slice.sh --real` exit 0, 36 PASS |
| S4-3, S4-4, chuẩn hoá NFC khi gửi, hộp thoại "Dừng rồi gửi" | T13 | Dev-7 | **NFC và "Dừng rồi gửi" XONG (headless); S4-4 nửa đầu PASS; S4-3 và S4-4 khởi động lại NOT DONE** (làn UI, 2026-12-02); test-checklist S4 vẫn PARTIAL |
| S3-2, S3-7/8, S3-10/11, mốc hiệu năng | T14 | Dev-7 | **S3-7 (phần UI), S3-10 PASS headless**; S3-8 BLOCKED (T16c); mốc hiệu năng NOT RUN; test-checklist S3 vẫn PARTIAL |
| Mốc queued, hiệu năng native, full output; S6 kiểm với VoiceOver | T15 | Dev-8 | test-checklist S5, S6 PARTIAL |
| Kiểm uid của peer ("khác uid bị từ chối") | T08a | Dev-1 | Evidence T08a, mục "Chưa đạt" |
| A-IME-1…4 (Telex, VNI, Hiragana) trên máy thật | T00 | Dev-6 + người gõ | BLOCKED-USER; gate để T13 lên DONE và phát hành |
| T19–T24 trên cửa sổ macOS thật: VoiceOver, trackpad, fullscreen, double-click zoom | T19–T24 | owner | BLOCKED-USER |

### 3. Finding QA còn mở
| Finding | Mức | Owner | Ghi chú |
|---|---|---|---|
| T02-F01: `{"type":7}` được decode thành `RunCompleted` | Major (đúng đắn) | Dev-2 | **FIXED (A2)**: `strict_tag!`, test cả 5 kiểu có tag; chờ Dev-5 xác nhận |
| T05-F01: host không kill tiến trình con của provider | Minor ở M2, Major ở M3 | Dev-2 | **BLOCKED-PARENT**: cần `nix` (feature `signal`) trong `crates/plugin-host`; đã hỏi parent. Phải sửa trước M3 |
| T09-F01: client tạo cursor cho run chưa subscribe | Minor | Dev-4 | **FIXED (A2)** |
| T09-F02, T09-F03: RunLost rồi resubscribe lặp mãi; kết nối không bao giờ ra `lost` | Minor | Dev-4 | F02 **FIXED (A2)**. F03 **DECIDED**: thêm đường server báo mất run; kết nối thử vô hạn theo spec §7, không thêm "lost" cho kết nối |
| T02-F02, T03-F02, T09-F04 | Minor/Info | Dev-2, Dev-4 | T03-F02 và T09-F04 **FIXED (A2)**; T02-F02 **PARTIAL** (`validate()` gọi ở client, chưa ở transport) |
| T07-F03: `Completed` ngay sau `Starting` vẫn ra `run.completed` | Info | PO quyết | |
| T03-F01: file DB tạo với quyền 0644 | Minor | Dev-4 | Daemon đã chặn bằng kiểm quyền 0700/0600 (`apps/server/src/wiring/worker.rs:264`); bản thân crate storage chưa sửa |
| T14-F02/F03/F04, T15-F03/F04, phần "0.000 ms observed" của T15-F05 | Minor | Dev-7, Dev-8 | T14-F02/F03/F04 **FIXED (T26)**; T15-F03/F04/F05 **FIXED (T27)** |
| T20-FIX-F01, T20-FIX-F02, T21-F02 | Minor | TL; Design (UX) cho T20-FIX-F02 và T21-F02 | T20-FIX-F01 **FIXED**; T20-FIX-F02 và T21-F02 **đề xuất ở review.md, chờ Design** |
| T23-F01: mở menu ngữ cảnh bằng bàn phím | Minor | TL | **FIXED (T25)**: Menu key / Shift+F10 của Rune core; hành động VoiceOver BLOCKED-USER |
| T24-F01, T24-F02 | Minor | TL | Đã chấp nhận ở ADR-0017; theo dõi |

Review độc lập: T18–T24 mới có tự review. Đề xuất Dev-6 (UI), DevOps (guard `check-ui-kit`), Security (feature `math`). Quy ước T17: mỗi task DONE có dòng review trong vòng 1 ngày.

### 4. Phần của milestone M2 mà run 1 để ngoài
Mục "Phạm vi" của run 1 xếp các phần này vào non-goals. Exit gate M2 (`milestones.md`) vẫn cần chúng, nên phải lập run sau và giao owner.
| Backlog | Việc | Hiện trạng |
|---|---|---|
| M2-05 | Supervisor của daemon | Daemon đã có (T08a/T08b), supervisor chưa |
| M2-06 | Settings schema | Chưa bắt đầu |
| M2-07 | Vault ACL | Chưa bắt đầu |
| M2-08 | Package registry (đầy đủ) | Chưa bắt đầu; T05 chỉ làm phần spawn provider |
| M2-01b | CI chạy macOS UI + Linux headless, gate fail chặn merge | Mới có `scripts/ci-local.sh` trên macOS; chưa có remote CI |
| Exit gate M2 | Restart/replay/migration, runtime độc lập UI, query có scope, hàng đợi có giới hạn | Đã có test rời (T03, T07, T08b) nhưng chưa ai chấm gate |
> Kế hoạch run 2 cho các mục trên (PROPOSED, chờ owner duyệt): [run2/plan.md](run2/plan.md).

### 5. Sổ sách còn lệch
- ~~`test-checklist.md`: dòng T02~~: đã sửa sau khi chạy lại test (28 test, A2); dòng T03 và T09 cũng cập nhật.
- ~~`break-task.md` chưa có dòng M2-T18~~: đã thêm (T25, theo STATUS.md).
- Toàn bộ thay đổi từ sau commit baseline `add2035` chưa được commit. Commit do owner quyết.
- `milestones.md` M2 đã chuyển sang IN PROGRESS trong lần rà này.
