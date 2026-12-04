# M2-T24: Rune kit là nền UI (TL, 2026-12-02)

**Kết quả:** đã xong phần nền, chưa migrate màn nào (đúng phạm vi T24).
- `scripts/ci-local.sh` exit 0, `CI-LOCAL: PASS`, 357 pass / 0 fail / 1 ignored, có thêm 2 gate mới `kit-guard` (0/0) và `kit-guard-selftest` (1/1) ([log](ci-local.log)).
- `scripts/dev-desktop.sh --check` exit 0, 3/3 ([log](dev-desktop-check.log)).
- `cargo deny check` exit 0 cho cả 5 cấu hình feature của `rune-kit` ([features/](features/)).
- 6 snap "hiện tại" exit 0 và 7 ảnh ghép [hiện tại | sau | mẫu kit] cho các lát T25–T30 ([composites/](composites/)).

## Sản phẩm

| Yêu cầu PO | Trạng thái | File |
|---|---|---|
| 1. Lấy đủ kit, rà feature, deny theo feature, giữ rev | **Xong** | ADR-0017 mục 5, `features/` |
| 2. ADR-0017, ranh giới, sửa chuẩn engineering + review-checklist | **Xong** | `docs/adr/ADR-0017-rune-kit-ui-foundation.md`, `docs/engineering/{ui-conventions,review-checklist,testing-ci,architecture-rules}.md`, `crates/design-system/{src/kit.rs,README.md}` |
| 3. Catalog | **Xong** | `docs/ui/rune-kit-catalog.md` (89 mục, 147 type/trait, 10 fn, 16 module, 34 ảnh demo) |
| 4. Gap audit | **Xong** | `docs/ui/rune-kit-gap-audit.md` (38 dòng, 11 GAP, baseline guard) |
| 5. Kế hoạch migrate T25–T31 | **Xong** | `docs/delivery/runs/M2/plan.md` mục "T24 → kế hoạch migrate", `break-task.md` dòng M2-T24…T31 |
| 6. Guard + test | **Xong** | `xtask/src/ui_kit.rs` (7 unit test), `xtask/src/main.rs`, `scripts/ci-local.sh` |

## Kiểm license theo feature (`features/`)
Mỗi cấu hình là một crate probe riêng trong `/tmp/emza-t24-features/<feature>/` gồm `rune-kit` cùng rev `71add23`, `default-features = false`, một feature, đủ 9 patch như workspace (mẫu: [`probe-Cargo.toml.math`](features/probe-Cargo.toml.math)). Probe dùng `deny.toml` y như của repo, rồi chạy `cargo deny check`.
- `deny-{none,syntax,markdown,mermaid,math}.log`: cả 5 đều `advisories ok, bans ok, licenses ok, sources ok`, exit 0. Cảnh báo `duplicate` trong log là loại không chặn, giống ci-local.
- `added-*.txt`: crate được thêm so với cấu hình `none`. `licenses.txt`: license của các crate đó.
- `blobs-sha256.txt`: sha256 của 2 blob wasm. `highlights.wasm` khớp README upstream. `ratex-math.wasm.deflate` chỉ được ghi lại, chưa có ai review.
- `*.metadata.err`: cảnh báo "patch … not used" của cargo, xuất hiện vì probe không kéo đủ mọi crate được patch. Không ảnh hưởng kết quả.
- Không bật feature nào trong workspace ở T24. Quyết định nằm ở ADR-0017 mục 5.

## Guard `check-ui-kit`
- Chạy trên repo: `OK check-ui-kit: 49 files, 26 baseline hits in 15 entries, 0 kit-gap exemptions, 11 gaps declared`.
- Self-test (inject `text_input(` vào `chat/view.rs`): `FAIL NEW apps/desktop/src/chat/view.rs raw-text-input: 1 hits, baseline 0. …`, exit 1.
- Unit test: `flags_each_hand_drawn_pattern`, `ignores_kit_calls_comments_and_test_modules`, `skips_test_files`, `baseline_holds_and_ratchets_both_ways`, `new_file_without_baseline_fails`, `declared_gap_marker_exempts_and_unknown_one_fails`, `rejects_malformed_audit_blocks`. Tất cả pass trong `ci-local.log`.
- Giới hạn: guard grep theo dòng. Nó không bắt được component chỉ vẽ chữ hay khung (bubble, breadcrumb), nên review vẫn phải đối chiếu với gap audit (ADR-0017, phần Hệ quả).

## Ảnh
- `scripts/snap.sh`: chụp 6 trạng thái "hiện tại" ở light @2x, kịch bản `normal` 10 s: `shell-chat`, `drawer` (540x900), `inspector`, `palette`, `settings`, `disconnected`. Lệnh và exit code nằm trong `snap-commands.log`.
- `scripts/compose.sh`: dựng `composites/T25…T30-now-after-kit.png` gồm [HIỆN TẠI | SAU (placeholder) | MẪU kit], cả ba cùng tỉ lệ @2x, không resize. Có thêm `T25-drawer-now-kit-peek.png`. Lát nào xong thì chạy `AFTER=<snap sau> scripts/compose.sh T2x` để thay ô giữa.
- Mẫu kit lấy từ `~/.cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/demo/` (`kit/shell-light`, `kit/markdown-code-light`, `kit/tree-light`, `kit/popup-list` + `side-ui-text-input`, `settings-light`, `side-ui-toast` + `side-components-card--warning`).

## Chưa kiểm chứng
- Chi phí build khi bật `markdown`/`syntax` (`rune-highlights` dịch wasm sang Rust lúc build): chưa đo, việc của T26.
- IME preedit trong kit `TextArea::plain`: kit chỉ có test commit (`text_area_chrome.rs:58`), chưa có test preedit hay candidate. Kiểm ở T26.
- `SplitView` với traffic lights T20-fix và drawer/inspector nổi (`GAP-09`): chưa POC, làm ở đầu T25.
- Blob `ratex-math.wasm` và font KaTeX (OFL) của feature `math`: cargo-deny không quét asset, cần Security review trước khi bật.
- Chưa có review độc lập.
