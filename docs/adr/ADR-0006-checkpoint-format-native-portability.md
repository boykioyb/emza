# ADR-0006: Định dạng checkpoint và tính portable so với native session

- **Status:** proposed · needs-POC — local: `P07.real`, `P12` (1 máy), `P02.real`/`P03.real` (native resume); remote: `P11.remote`, `P12.remote`
- **Owner:** TL · POC executor đề xuất: Dev-2 (Backend)
- **Nguồn:** decisions.md (open ADR #6), R06, `providers-context.md`, `runtime-concurrency.md`, `cluster.md`
- **Ngày:** 2026-12-01 (M0-T02)
- **Gate:** tách theo `dependency-graph.md` §2.1 (rework F01, 2026-12-01):
  - `ADR-0006` (local) đóng trước **M4** (adaptive recovery), bằng evidence trên 1 máy cộng provider thật. Provider thật đã là điều kiện cứng của M3, nên không thêm blocker mới.
  - `ADR-0006.remote` đóng trước **M5** (node loss recovery), bằng 2 Mac Mini thật.
  - Mock/PROVISIONAL ở M1 không đóng ADR này.

## Context
Checkpoint phải khôi phục goal/task/version, workspace revision/patch, evidence, công việc còn lại, capability provider. Không có live process migration; không chuyển được hidden reasoning hay cache mờ của provider. Native resume chỉ dùng khi provider hỗ trợ (Claude `--resume`, Codex `thread/resume` — đọc tài liệu, chưa kiểm, xem ADR-0002) và thường gắn với node/account.

## Alternatives
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Chỉ dựa native session resume | Rẻ token, giữ ngữ cảnh đầy đủ | Gắn node/account/provider; không cross-provider |
| B | Portable checkpoint (manifest có version + blob content-addressed + git ref/patch) kèm native session ref tùy chọn | Cross-node/provider; kiểm chứng được | Tốn token khi tái tạo context; summary mất chi tiết |
| C | Snapshot toàn bộ thư mục làm việc + transcript thô | Đầy đủ | Lớn, lộ secret, không portable giữa provider |

## Trade-offs
B là nguồn sự thật; native ref chỉ là tối ưu khi cùng provider/account/node. C vi phạm redaction và tốn dung lượng.

## Decision dự kiến
1. **B** với native ref tùy chọn. Manifest gồm: `schema_version`, goal/task id + version, worker lineage, lease epoch lúc tạo, workspace (repo, base commit, patch/bundle cho thay đổi chưa commit, hash), evidence refs, quyết định, việc còn lại, test result, context refs, provider capability snapshot, native session ref (opaque, có node/account affinity).
2. Blob lưu content-addressed, ghi atomic + verify hash; checkpoint bất biến.
3. Resume: cùng provider/account/node và capability `resume=supported` → native; ngược lại → session mới + portable handoff; cùng task/worker lineage, retry history không reset.
4. Định dạng serialization (JSON có schema version là ứng viên) chốt trong P07.

## Consequences
Checkpoint là dữ liệu nhạy cảm → redaction trước khi lưu, scope vault/project, tôn trọng retention/GC (ADR-0012). Code chưa đồng bộ có thể mất giữa hai checkpoint — ghi rõ cho user.

## POC để đóng
| Phần | POC (node trong graph) | Điều kiện | Gate |
|---|---|---|---|
| Local | `P07` → `P07.real` | Chuyển task giữa 2 provider bằng checkpoint, giữa 2 node process trên 1 máy; goal và code revision khôi phục đúng; không claim hidden state. Lần chạy M1 với provider mock = PROVISIONAL; đóng ADR cần chạy lại với provider thật | M4 |
| Local | `P12` (1 máy) | `kill -9` / partition giả lập → recovery từ checkpoint, verify hash manifest | M4 |
| Local | `P02.real`, `P03.real` | Hành vi native resume thật; không hỗ trợ thì ghi capability `unsupported`, ADR vẫn đóng được vì portable checkpoint là nguồn sự thật | M4 (evidence đã bắt buộc từ M3) |
| Remote (`ADR-0006.remote`) | `P11.remote`, `P12.remote` | Node thật mất → khôi phục checkpoint trên node khác; MacBook ngắt kết nối không làm mất run | M5 |

M1 chỉ cần trạng thái của `P11.remote`/`P12.remote`: evidence thật, hoặc `BLOCKED-USER` kèm mitigation (cạnh mềm).

## POC evidence / rủi ro (M1, 2026-12-01)
Status giữ nguyên **proposed**. Theo bảng trên, `P07` với provider mock là PROVISIONAL; đóng ADR cần `P07.real` (BLOCKED-USER tới khi có account test) và `P12`.

- **P07 local, PASS 3/3 checklist, PROVISIONAL-mock** ([P07.md](../poc/results/P07.md)). Code POC ở `poc/P07-handoff/`. TL chạy lại: fmt, clippy, `cargo test --offline` đều exit 0 (11 integration + 2 unit test).
  - Checkpoint dạng B tạo và khôi phục được: manifest + blob content-addressed, ghi atomic, file 0444, verify hash mỗi lần đọc.
  - Restore chạy ở process và node khác, goal và `head_commit`/tree khớp. Sửa manifest hay blob đều bị phát hiện, không để lại workspace dở.
  - `not_transferable` bắt buộc khai `hidden_reasoning`, `provider_opaque_cache`, `native_session_state`.
  - Native resume **chưa chạy thật**. Hàm quyết định native/portable chỉ là policy.
- **Đề xuất cho Decision #4 (chưa chốt):** JSON + `schema_version` + `deny_unknown_fields` + migrate trong bộ nhớ (v1 → v2 không ghi lại file) + id = sha256 của bytes manifest. Còn mở:
  - bytes chưa canonical, id phụ thuộc thứ tự field;
  - chưa so với định dạng khác;
  - chưa đo blob lớn.
- **Yêu cầu bắt buộc trước khi checkpoint thành code sản phẩm (M4), rút từ review P07:**
  1. **Lệnh git của checkpoint không được chạy lệnh do workspace cấu hình.** Probe TL cho thấy `core.fsmonitor`, `filter.<x>.clean`, `diff.<x>.textconv`, `diff.external` trong `.git/config` của worker đều chạy được dù đã có `core.hooksPath=/dev/null` (P07 F3).
     - Hướng xử lý: sandbox của worker deny ghi `.git/config`, `.git/hooks/`, `.git/info/` (liên quan ADR-0003, P06); git của checkpoint tắt fsmonitor, ext-diff, textconv và không dùng filter; hoặc chạy checkpoint trong cùng sandbox profile với worker.
  2. **Redaction phải che trọn khối bí mật và quét lại sau khi redact.** Khóa PEM hiện chỉ bị che 64 byte đầu (P07 F1). Tên secret phải khớp theo token, không theo chuỗi con (F4: `max_tokens=` bị từ chối nhầm).
  3. **Bundle cho commit chưa push**, bắt buộc trước `P11.remote`/M5 (F5). P07 hiện clone từ repo nguồn local.
  4. **Capability resume có 3 trạng thái kèm `source`** (mock/measured). Chỉ chọn native khi `supported` đã được đo ở `P02.real`/`P03.real` (F6).
  5. Schema v1 sản phẩm bổ sung: `goal_id`, lineage `{worker, seq, parent, retries}`, trạng thái của acceptance, lý do của decisions, `account_ref`, kiểm path của file ref (F7, F10).
