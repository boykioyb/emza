# Evidence M2-T17 follow-up · sửa finding review còn mở

Dev-8, 2026-12-02. Sửa các finding Minor còn mở của T12/T15 cộng các điểm "còn mở ngoài vùng" mà T16c ghi cho Dev-8 (safe_error chung, `wrap_anywhere` trong `StreamText`, ô bảng `format.rs`), gộp trạng thái kết nối về StatusBar và căn giữa placeholder ô tìm kiếm.

## Ảnh

Chụp bằng `--snap` headless của binary Rune đã build (cùng cách evidence T15). `screencapture` không dùng được trong phiên này vì terminal thiếu quyền Screen Recording (mọi cửa sổ, kể cả Finder, đều ra ảnh trắng).

```sh
EMZA_PREFS_DIR="$(mktemp -d)" EMZA_SHELL_PHASE=ready EMZA_DEV_INSPECTOR=1 \
  EMZA_DEV_SCENARIO=normal target/debug/emza-desktop \
  --theme dark --size 1440x800 --at 2.0 --snap native-inspector-search-dark.png
# tương tự --theme light → native-inspector-search-light.png
```

| Ảnh | Theme | Thấy gì |
|---|---|---|
| [native-inspector-search-dark.png](native-inspector-search-dark.png) | dark | Sidebar với ô "Tìm thread…" căn giữa chữ (placeholder không còn dính mép trên), inspector dock phải |
| [native-inspector-search-light.png](native-inspector-search-light.png) | light | Cùng trạng thái, theme sáng |

## Log

- [ci-local.txt](ci-local.txt): `scripts/ci-local.sh` exit 0, `CI-LOCAL: PASS` (95 test pass, 1 ignored).
- [dev-desktop-check.txt](dev-desktop-check.txt): `scripts/dev-desktop.sh --check` exit 0, 3/3 (`usage`, `no_usage`, `slow`).
