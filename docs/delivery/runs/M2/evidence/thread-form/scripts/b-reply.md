Mình chia làm ba phần:

1. **Sidebar**: bộ chuyển dự án và danh sách group.
2. **Feed**: thread theo ngày, nạp thêm bằng `ThreadPager`.
3. **Thread**: tin kiểu Slack, thread con gọn.

```rust
let page = client.list_threads_page(group, None, 50)?;
```
