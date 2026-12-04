# T16c (làn backend): evidence

Thiết kế và review: [../T16c/design.md](../T16c/design.md). Hợp đồng chốt 7 trong `break-task.md`, mục "Làn backend".

| File | Nội dung |
|---|---|
| `mutation.log` | 9 đột biến (bỏ quét `lost`, khóa không từ chối, lỗi `lost` không gửi, không cắt frame, replay đổi được trạng thái, không debounce, lỗi sau ack bị bỏ, hàng đầu không xin run cũ…), đều đỏ đúng test |
| `counts.log` | Số request và event khi mở UI: trang 20 run = 1 `thread.history`, 3 replay, 9 event; 40 lần đổi lựa chọn trong 0,64 s = 0 request thừa, dừng thì 1 |
| `dev-desktop-check.log` | UI headless với daemon thật + mock (usage, no_usage, slow): đóng rồi mở lại thấy đủ câu hỏi, trạng thái và text |
| `e2e-slice.log` | `scripts/e2e-slice.sh --real` exit 0: kill -9 → run `lost` (error reply, không event giả) và history khớp |
| `e2e-slice-before-history-step.log` | Cùng script, trước khi cập nhật kỳ vọng `[restart]`: 2 FAIL vì run mất giờ được báo là `lost` (hành vi mới, đúng). Giữ lại để thấy kỳ vọng cũ đã đổi |
| `ci-local.log` | `scripts/ci-local.sh` ở commit cuối |
| `daemon-sigterm-check.log` | `scripts/daemon-sigterm-check.sh` exit 0 sau khi provider chạy trong process group riêng: SIGTERM, provider được dọn, socket xóa |
