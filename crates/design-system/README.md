# emza-design-system

- **Purpose:** semantic tokens (dark/light palette, 4 px spacing, radius) and later shared components.
- **Public API (M2 skeleton):** `Rgb`, `Palette`, `DARK`, `LIGHT`, `palette`, `space`, `radius`.
- **Allowed deps:** internal: none (F1); external: rune, rune-kit (only crate allowed to depend on rune-kit; `docs/architecture/dependency-graph.md` §1.3–1.5, checked by `cargo xtask check-architecture`).
- **Invariants:** feature views use token names, never raw hex; body and secondary text meet WCAG AA (unit test).
- **Tests:** `cargo test -p emza-design-system`.
- **Filled by:** M2-T10 (`docs/delivery/runs/M2/break-task.md`).

## Components (M2-T10)
Mỗi component là struct dữ liệu + `view(&self, &Theme) -> El`; caller gắn `.key()/.on_press()`.
`Theme::new(cx.system_dark())` cho màu Rune; `rune_color(Rgb)` cho ca lẻ. Xem `src/components/mod.rs`.
`MessageBubble` (`GAP-01`), `RunFooter`, `UnknownValue`/`Reported` (`GAP-08`), `ConnectionBanner`/`BannerKind` (trên
kit `Card` + `Button`, `GAP-04`), `StatusBar` (`GAP-11`), `Breadcrumb` (`GAP-10`), `Avatar` (`GAP-03`),
`AttachmentChip`/`AttachmentState` (`GAP-06`, chưa app nào dùng), `ComposerFrame` (chỉ khung; input/IME thuộc T13).
T31: `ThreadRow` (dữ liệu của hàng sidebar; app vẽ bằng `SidebarRow`) và `RunStatus` chuyển sang
`apps/desktop/src/sidebar/row.rs`; `StreamText` xoá (app dùng `Markdown`).

## Rune kit là nền UI (M2-T24, ADR-0017)
- `emza_design_system::kit` re-export **toàn bộ** `rune_kit` ở rev pin (`pub use rune_kit::*`) cộng preset Emza (`overlay`, `dialog`, `primary`, `sidebar`, `split_pane`, `segmented`, `switch`, `settings_card`, …). App lấy kit bằng `theme.kit()` hoặc preset, không thêm `rune-kit` vào Cargo.toml của mình.
- Crate này là lớp mỏng: map theme → `Kit`, preset, nhãn a11y tiếng Việt, và wrapper `Icon`/`IconButton`/`Spinner`. Không thêm component tự vẽ trùng với kit. Component mới chỉ được thêm khi kit không có, có dòng `GAP-NN` trong `docs/ui/rune-kit-gap-audit.md` và ADR ngoại lệ (ADR-0017).
- Component tự vẽ còn lại là các khoảng trống kit đã khai (`GAP-NN`) và khung của Emza (`ComposerFrame`, `StatusBar`); đã xoá: `TabBar` (T25), `InspectorTab` (T27), `ThreadRow` và `StreamText` (T31). Khối `kit-baseline` của gap audit **rỗng** từ T31; `cargo xtask check-ui-kit` chặn thêm pattern tự vẽ mới (mọi dòng mới phải đi qua kit hoặc mang `// kit-gap: GAP-NN`).
