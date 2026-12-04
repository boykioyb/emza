# Evidence M2-T15 · Inspector S5 và banner S6

Dev-8, 2026-12-01. Scope là Inspector và banner trên playback T10a. Footer chat T14 chọn đúng lần chạy, kể cả khi fixture dùng lại cùng run ID ở lần Retry. Wiring daemon thật thuộc T16c. Raw Events và clipboard dùng cùng bản JSON đã lọc. Các trường văn bản tự do bị che toàn bộ tại biên Inspector.

| Ca | Kết quả | Bằng chứng và giới hạn |
|---|---|---|
| S5-1 | PASS headless | Click footer mở đúng run/lần Retry. Nút Đóng hoặc Esc trả focus về footer tại layout dock và overlay. |
| S5-2, S5-3, §8 | PASS headless | Thiếu usage hiện Unknown cho input/output/cost/quota. Có usage hiện 120 và 45 kèm observed. Footer hiển thị Unknown hoặc tổng observed tương ứng. |
| S5-4 | PARTIAL | TTFT 190 ms, thời gian từ delta đầu đến delta cuối 600 ms và tổng từ started đến completed 900 ms khớp fixture. Test qua nửa đêm giữ chênh lệch 136 µs. Queue wait hiện Unknown vì wire chưa có mốc queued. |
| S5-5 | PASS headless | Dữ liệu thử có Bearer và key giả đi qua Raw Events, ra màn hình và clipboard bộ nhớ đều chỉ thấy phần đã che. |
| S5-6 | PARTIAL | Timeline/Raw có event mới khi playback tiến và nội dung chat cập nhật. Độ mượt cửa sổ native còn chờ đo. |
| S5-7 | PASS headless | Lỗi provider xuất hiện ở Overview và event `run.failed` có ở Raw. |
| S5-8 | PARTIAL | Test inject output 1 MiB, chỉ dựng metadata, nút mở chi tiết chỉ hiện kích thước đã che. Xem toàn bộ output cần nguồn đọc an toàn, ngoài phần Tools tối giản. |
| S5-9 | PASS headless | Overlay ở 900 px giữ geometry của chat và nội dung khi đóng. |
| S6-1, S6-2 | PARTIAL | Mất kết nối mô phỏng hiện banner trong frame kế, giữ cache/lựa chọn, Thử lại rồi hiện restored 3 s và phát tiếp event không trùng. Kill/restart daemon, khóa Gửi và giữ draft thật chờ T13/T16c. |
| S6-3 | PARTIAL | Cây Rune có role status, nhãn đầy đủ và icon kèm chữ. Còn kiểm tay VoiceOver. |

`scripts/ci-local.sh` exit 0, gồm fmt, check, clippy, test (desktop 64 pass), doctest, architecture, graph và cargo-deny. `cargo check -p emza-desktop --release --locked --offline` exit 0, còn cảnh báo kế thừa vì S1 chỉ dựng `Phase::Loading` và `Phase::RuntimeDown` từ mock/debug. [CI](ci-local.txt) · [Release check](release-check.txt).

Ảnh từ binary Rune đã build. [Dark, disconnected và Unknown](inspector-dark.png) · [Light, disconnected và Unknown](inspector-light.png) · [Dark, overlay 900 px và observed](inspector-overlay-dark.png).

```sh
cargo build -p emza-desktop --locked --offline
EMZA_PREFS_DIR="$(mktemp -d)" EMZA_SHELL_PHASE=ready EMZA_DEV_INSPECTOR=1 EMZA_DEV_SCENARIO=missing-usage EMZA_DEV_DISCONNECTED=1 target/debug/emza-desktop --theme dark --size 1440x800 --at 0.1 --snap docs/delivery/runs/M2/evidence/T15/inspector-dark.png
```

QA (Dev-6/QA-1) kiểm VoiceOver đọc banner khi mất và phục hồi kết nối, focus từ footer qua panel rồi quay về khi đóng, overlay khi resize. Sau T16c, kill/restart daemon trong lúc có draft và run đang stream, kiểm trạng thái sau replay và thời gian banner.
