# M2 — Review (run 2: kế hoạch phần exit gate còn thiếu)

Đối tượng review: [plan.md](plan.md), [break-task.md](break-task.md), [test-checklist.md](test-checklist.md). Đây là **review tài liệu kế hoạch**, chưa có code nào để review. Theo `docs/engineering/review-checklist.md`: verdict PASS/FAIL/BLOCKED, finding có mức độ + vị trí + evidence + ảnh hưởng + cách sửa, test đã chạy, rủi ro còn lại, bước tiếp.

## 1. Tự review (người lập kế hoạch, 2026-12-02)

### Lệnh đã chạy
Chỉ đọc và tra cứu; **không** build, không chạy `ci-local` (đúng brief).
| Việc | Cách | Kết quả |
|---|---|---|
| Điểm xuất phát | `git rev-parse HEAD` = `git rev-parse m2/run1-baseline` = `d99be2ca…`; `git status` sạch | khớp, không cần `reset` |
| Đọc code baseline | `apps/server`, `crates/{storage,runtime,plugin-host,transport,application,domain}`, `sdk`, `packages/providers/mock` | số liệu hàng đợi, mã thoát, schema v1, lỗ `admission_error` (plan mục 3) |
| Tra crates.io API | `toml`, `semver`, `sha2`, `nix`, `proptest`, `ed25519-dalek`, `jsonschema`, `rusqlite`, `fs2`, `fd-lock` | version, license, MSRV ghi ở plan 5.5 và 13 |
| Tra tài liệu Rust | `std::fs::File::try_lock` (1.89.0), `CommandExt::process_group` (1.64.0) | plan 5.1, 13 |
| Tra bảng giá | docs.github.com "about billing for GitHub Actions" | plan 5.6; nhãn runner macOS arm64 **không** có trên trang: Unknown |
| Đối chiếu cache | `~/.cargo/registry/src` có `semver-1.0.28`, `sha2-0.11.3`, `toml-0.9.8`; `Cargo.lock` sản phẩm có `semver` 1.0.28, chưa có `sha2`/`toml` | plan 5.5 |

### Checklist `review-checklist.md`
| Mục | Kết quả | Ghi chú |
|---|---|---|
| Goal, task ID, acceptance, non-goals liên kết; không mở rộng phạm vi ngoài | Có | Mỗi task `M2-R2-xx` có Backlog, Depends, Acceptance, Evidence, Non-goals. Phạm vi file giới hạn `run2/` + một dòng trỏ; code của các task chỉ tạo khi owner duyệt |
| Đúng crate/module, graph hợp lệ, không trùng logic local/remote | Có, kèm 3 điểm cần xtask xác nhận | (1) validation settings đặt ở `crates/settings` (generic theo port), storage lưu JSON mờ vì F3 cấm `storage→settings`; (2) settings khai báo từ gói đi qua composition root vì F3 cấm `plugin-host→settings`; (3) `supervisor: client protocol telemetry` đã có trong graph, `nix` cần dòng `allow` |
| Typed invariants, error mapping, cancellation, bounded resources, retry | Có (ở mức thiết kế) | Máy trạng thái gói ở domain/application; mọi con số ngưỡng PROVISIONAL; kiểm kê hàng đợi G6 |
| Authorization ở boundary, cách ly vault/node, không rò secret, external effect | Có | Default deny, principal từ kết nối, không cache grant, audit không chứa nội dung; **chưa có** egress mới. Vault cần Security duyệt (R2-30) |
| DB constraint/index/transaction/migration + rollback | Có | Sổ cấp số v3–v6; ca ngắt giữa chừng, DB hỏng, đĩa đầy; `down` chỉ dev/test (Q10) |
| Protocol compatibility, idempotency, replay, stale lease | Có phần cần | Lệnh additive, fixture round-trip; replay trong G2; stale lease N/A (M4/M5) |
| UI token/layout/a11y | **N/A** | Run 2 không đụng UI |
| UI dùng kit (ADR-0017) | **N/A** | Như trên |
| Plugin contract, capability, version, uninstall | Có | Manifest v1, grant, `pending_approval`, quarantine, gỡ giữ dữ liệu |
| Unit/integration/negative test + CI gate; evidence thật cho claim năng lực | Có | `test-checklist.md` có cột loại `P`; không claim sandbox/quota/resume |
| Hiệu năng hot path; không queue/cache/process không giới hạn; cleanup bảo vệ tham chiếu | Một phần | Hàng đợi có trần; chưa đo hiệu năng (ngoài phạm vi, số PROVISIONAL) |
| Tài liệu, ADR, STATUS, changelog, evidence; giới hạn nêu rõ | Có | 4 ADR mới được lập thành task (ADR-0018 ở R2-01, ADR-0019 ở R2-10, ADR-0020 ở R2-30, ADR-0021 ở R2-40); `STATUS.md` do làn thực thi cập nhật, **không** sửa trong lượt này; Unknown ở plan mục 13 |
| Reviewer kiểm requirement coverage và regression | Xem mục 2 | |

### Tự đối chiếu brief
| Yêu cầu brief | Có trong plan? |
|---|---|
| Mục tiêu, phạm vi, non-goals, constraint | Mục 1, 2 |
| Phương án + trade-off từng mục, có đề xuất | Mục 5.0–5.7 |
| Đồ thị phụ thuộc, kèm phụ thuộc vào làn backend; migration run 2 từ v3 | Mục 6.1–6.3 |
| Rủi ro, failure mode, security | Mục 7 |
| Exit gate chấm từng tiêu chí + evidence | Mục 9 (G0–G10), mục 10 |
| Ước lượng S/M/L | Mục 11 |
| Câu hỏi mở (Security cho vault ACL) | Mục 12 (Q5, Q6) |
| Kiểm upstream, ghi version; crate mới qua allowlist/`cargo deny`, không sửa allowlist | Mục 5.5, 13; break-task "Hợp đồng chốt" #7 |
| M2-01b: phương án, BLOCKED-USER cho remote/runner | Mục 5.6, R2-52 |
| Một dòng trỏ trong `plan.md` run 1 | Có (xem lịch sử commit) |

### Điểm tự thấy còn yếu (đưa vào review độc lập)
1. Một số số liệu hàng đợi (mục 10) mới đọc từ hằng số, chưa đọc hành vi khi đầy (Q-01, Q-03, Q-09 ghi "chưa thấy/cần xác nhận").
2. G0 (M1 đóng, 7 ADR accepted) nằm ngoài quyền run 2 nên kết quả tốt nhất là PASS có điều kiện; cần owner xác nhận cách hiểu.
3. Ước lượng S/M/L chưa hiệu chỉnh với tốc độ thực của làn backend.
4. Quyết định "vault chỉ trong tiến trình, không wire" hơi hẹp hơn chữ "vault ACL" ở `vault-learning.md` (MCP gateway thuộc M6-04); cần Security xác nhận.

## 2. Review độc lập (subagent `opus`, 2026-12-02)
Phạm vi giao cho reviewer: ba file kế hoạch, `docs/engineering/review-checklist.md` và bảng yêu cầu của brief (không đưa kết luận của người lập). Reviewer chỉ đọc code ở `d99be2c`, không build, không chạy cargo; kiểm bằng `rg` rằng 17 tên test mà kế hoạch gọi là "đã có" đều tồn tại.

**Verdict của reviewer: PASS có điều kiện, chưa giao owner được cho tới khi sửa 10 finding Major.** Không có finding Critical (chưa có code). Người lập đã tự đối chiếu lại mã nguồn cho M1, M2, M7 trước khi sửa: cả ba đúng (`stage_failure` trả `Ok` cho lỗi provider; `backend()` trả 70 cho mọi lỗi khởi tạo khác `provider_failed`; `list_threads`/`replay_run_events` truyền `-1` làm giới hạn, `list_messages` không `LIMIT`).

**Đã kiểm đúng (reviewer xác nhận):** lỗ `Wiring::start` không kiểm `admission_error` (nhưng cơ chế kích hoạt sai, xem M1); các hằng số hàng đợi; mã thoát 0/64/69/70/73/75/78; DB mở trước `bind`; `migrate_to` đòi bước liên tiếp; plugin-host chỉ kill pid, chưa kiểm uid peer; pin `nix` 0.28.0 feature `signal`, `semver` 1.0.28 trong lock, `toml-0.9.8`/`sha2-0.11.3` trong cache; cạnh `supervisor: client protocol telemetry` có trong graph; settings của gói qua composition root đúng F3/F7; số task/kích cỡ khớp nhau.

### Finding và cách xử lý
| # | Mức | Nội dung | Xử lý |
|---|---|---|---|
| M1 | Major | Provider crash **không** đặt `admission_error` (lỗi được `stage_failure` nuốt); trạng thái hỏng thật là daemon vẫn nhận run và mọi run fail, không ai respawn. Ngược lại, `invalid_provider_event` đặt `admission_error` ngay, nên "thoát 70" khiến một provider gửi sai một event làm daemon thoát và breaker dừng, trái G1 | **Đã sửa.** Plan mục 3 (cơ chế thật), 5.1 (tách lỗi provider khỏi lỗi storage/bất biến; `provider=down`; mở rộng phạm vi R2-11 sang runtime/plugin-host); R2-11 viết lại; HLT-05, HLT-09, HLT-10 |
| M2 | Major | Mã 70 mang quá nhiều nghĩa (DB mới hơn, DB hỏng, thiếu bước migration đều thành 70) → vòng restart tất định; mã 75 là `EX_TEMPFAIL` trong `sysexits.h`; chưa có ADR cho hợp đồng mã thoát | **Đã sửa.** ADR-0019 giao cho R2-10; bảng 5.1 ghi nguồn từng mã; DB mới hơn/hỏng → 78, quyền/đường dẫn → 73; HLT-11, SUP-02; ghi lệch của mã 75 |
| M3 | Major | `killpg` của supervisor không chạm provider vì T05-F01 đặt provider vào nhóm riêng; mock thoát nhờ stdin EOF nên SUP-09 PASS "nhờ may"; macOS không có `PDEATHSIG` không có nghĩa là không có cách | **Sửa một phần.** Plan 5.1 mục "Dọn tiến trình con và daemon mồ côi": đề xuất ống lifeline/kqueue cho supervisor→daemon, daemon `killpg` nhóm provider; daemon bị SIGKILL + provider thật có cháu **chưa có cách đã kiểm**, ghi PARTIAL/Unknown cho tới M3; SUP-09b bắt buộc kết quả PARTIAL, không cho PASS bằng mock, và được ghi là mục mang sang gate M3 để quy tắc phán quyết vẫn cho PASS có điều kiện (đã sửa sau lượt tự kiểm cuối: trước đó G1 đòi "không mồ côi" mâu thuẫn với kỳ vọng PARTIAL). Cơ chế cụ thể là điểm mở của ADR-0019/Q7, **chưa kiểm chứng** |
| M4 | Major | Hai dòng `allow nix` thành phép giao, xtask fail; thiếu `transport` | **Đã sửa.** Một dòng gộp `allow nix: server transport plugin-host supervisor` do integrator giữ (plan 5.5, R2-12, hợp đồng chốt #7) |
| M5 | Major | Quy tắc phán quyết cho "PASS có điều kiện" khi G0 hở | **Đã sửa.** Plan kết luận đầu và mục 9: G0 chưa đạt → BLOCKED; dòng G0 trong test-checklist |
| M6 | Major | Sổ migration cho đánh lại số nhưng storage chỉ so số nguyên; v5 vault đứng trước v6 package làm registry bị chặn bởi duyệt vault; thiếu cạnh tuần tự | **Đã sửa.** Plan 6.2: v3 `schema_step` (kiểm tên bước, `E_SCHEMA_MISMATCH`), số cấp lúc merge, vault xuống v7; mermaid ghi chú tuần tự; R2-01, MIG-11/12 |
| M7 | Major | G5/G6 tuyên bố quá mức; thiếu truy vấn không trần, `subs` không trần, `list_local_threads(None)`; ba dòng "chưa thấy" thật ra trả lời được từ code | **Đã sửa.** Plan mục 3, 9 (G5 "một phần"), 10 (bổ sung dòng, điền hành vi đã đọc); **task mới R2-03** (trần truy vấn và `subs`); BND-01…06, Q-14/15 |
| M8 | Major | "Plugin không có đường tới DB" không kiểm chứng được với provider process cùng uid; registry mở cửa cho gói bên thứ ba | **Đã sửa.** Plan 5.3 (giới hạn nêu thẳng, P13 là WASM không áp cho process), 5.4 (gói process là mã tin cậy ngang người dùng; `package.install` chỉ ở dev/test); SEC-V-03, SEC-P-05 đổi thành Unknown/rủi ro còn lại; Q6 |
| M9 | Major | Pha `starting` lúc migration không làm được vì DB migrate trước `bind` | **Đã sửa.** R2-11 đổi thứ tự khởi động (phối hợp T16c #2), hoặc supervisor chịu "connection refused" trong hạn `starting`; HLT-07, SUP-10 |
| M10 | Major | Chọn provider qua registry làm hỏng kênh stable; chưa có cách đưa mock vào registry; script ngoài phạm vi; cổng mock bị nới | **Đã sửa.** Plan 5.4: stable giữ đường env, seed gói first-party từ thư mục built-in, publisher `emza` giữ riêng, cổng build/profile giữ nguyên (manifest chỉ là điều kiện AND); R2-44 thêm script và `env.rs` vào phạm vi; Q15; PKG-25 |
| m1 | Minor | Ngưỡng health có thể giết daemon khỏe (worker chặn tới 30 s + 5 s; 64 kết nối) | **Đã sửa.** Sàn > 35 s, slot/socket riêng cho health (plan 5.1, R2) |
| m2 | Minor | `SQLITE_FULL` không retryable → wedge và restart lặp | **Đã sửa.** R2-01 ánh xạ retryable; supervisor không restart khi đĩa đầy; MIG-08, SUP-16 |
| m3 | Minor | Principal của vault không có đường kiểm; đặt ở `crates/vault` thì capability khác không dùng được | **Đã sửa.** Principal ở `application`/`domain`, chỉ composition root dựng; bỏ phụ thuộc T08a khỏi R2-31; VAU-06, SEC-V-06 |
| m4 | Minor | G10 hẹp hơn việc cần làm (`EMZA_MOCK_SCENARIO`, `"usage"`, ánh xạ id↔`hello.provider`, `env.rs`) | **Đã sửa.** R2-44, ADR-0021, quét toàn bộ `crates/*` và `apps/*` |
| m5 | Minor | Quarantine và breaker chưa ăn khớp; ca settings của uninstall không quan sát được ở plugin-host | **Đã sửa.** Bộ đếm lỗi lưu bền (R2-42, R20); ca chuyển sang R2-44 (PKG-24) |
| m6 | Minor | Chưa chốt ai sở hữu kết nối SQLite | **Đã sửa.** ADR-0018 chốt một kết nối ghi duy nhất (plan 6.2 điểm 6, R2-01) |
| m7 | Minor | Thiếu fake adapter trong G8, property test cho state machine/ACL, fuzz manifest, ADR-0011 #5 | **Đã sửa.** G8; vét cạn cho R2-31/R2-42; bảng ca bẩn + PRNG seed cho R2-41 (không thêm crate fuzz); SET-15 từ chối mọi mở rộng |
| m8 | Minor | Hook `pre-merge-commit` không chạy với fast-forward hay merge có xung đột | **Đã sửa.** R2-53 `merge.ff=false` + kiểm ở `pre-push`; CI-04; rủi ro R21 |
| m9 | Minor | Tải image container là egress, cần Security duyệt | **Đã sửa.** Plan 5.6, Q13, R2-51 |
| m10 | Minor | Mermaid thiếu cạnh và R2-53; thứ tự gợi ý mâu thuẫn Depends; R2-20 thiếu R2-00 | **Đã sửa.** Thêm các cạnh `R2-00 → …`, `BE → R2-41/51/31`, `R2-51 → R2-52`, R2-53; R2-20/R2-31/R2-41 chỉ thêm vào `Cargo.toml` sau `BE`. Ghi chú: cạnh `T08a → R2-31` bỏ vì R2-31 không còn phụ thuộc T08a |
| m11 | Minor | Một số acceptance chưa có ca | **Đã sửa.** Thêm ENT-01, HLT-08, SET-19, PKG-23, và mở rộng SET-05, PKG-02, CI-01, CI-07 |
| m12 | Minor | `tests/security/*.rs` không được Cargo tự nhận | **Đã sửa.** R2-33, R2-45, R2-60 thêm `tests/Cargo.toml` với `[[test]] path`; ghi chú ở test-checklist mục H |
| m13 | Minor | Run `lost` có thể không bao giờ kết thúc ở client nếu T16c không ghi event kết thúc | **Chuyển làn backend.** Plan 5.1 và G1 (REC-01) ghi là điểm cần xác nhận với T16c; không tự đoán |
| m14 | Minor | `Backend::health` có mặc định là nguy hiểm | **Đã sửa.** Không có cài đặt mặc định (R2-10, HLT-03) |
| Nit | — | "4 ADR mới" nhưng ADR-0019 bỏ trống | **Đã sửa:** ADR-0019 là hợp đồng mã thoát (R2-10) |
| Nit | — | Danh sách kéo theo của `sha2` thiếu crate; `toml` 0.9.8 trùng `toml_datetime` | **Đã sửa:** ghi Unknown cho danh sách đầy đủ, ghi cảnh báo `multiple-versions` |
| Nit | — | "Runner tự host miễn phí" chưa xác minh độc lập | **Đã sửa:** thêm Unknown |
| Nit | — | Chú thích đầu `apps/server/src/main.rs` thiếu mã 70 và 78 | **Không thuộc kế hoạch** (là code, vùng làn backend): chuyển làn backend, xem báo cáo |

### Rủi ro còn lại sau review
1. **Cơ chế dọn khi supervisor/daemon chết (M3)** chưa kiểm chứng; kết quả dự kiến PARTIAL (SUP-09b). Cần ADR-0019 và có thể một POC nhỏ trên macOS 27.0 cho ống lifeline/kqueue.
2. **Phụ thuộc làn backend** (T16c: thứ tự khởi động, mã thoát khóa DB, event kết thúc của run `lost`; T05-F01) vẫn là rủi ro lớn nhất về lịch; kế hoạch không có ngày.
3. **G0 nằm ngoài quyền run 2:** nếu owner không đóng M1 và 7 ADR thì M2 vẫn BLOCKED.
4. Ước lượng S/M/L chưa hiệu chỉnh; reviewer không phản đối nhưng cũng không kiểm.

### Verdict sau xử lý
**PASS có điều kiện cho kế hoạch.** Điều kiện: owner trả lời Q1–Q4, Q14 (mục 12 của plan) và Security duyệt R2-30 trước khi viết code vault; Security và TL xem lại mục 5.1 (cơ chế dọn) và 5.4 (đường chuyển tiếp stable, gói process). Chưa chạy lượt review thứ hai: các sửa ở trên chưa được reviewer độc lập xác nhận lại (**không** ghi là đã xác nhận).
