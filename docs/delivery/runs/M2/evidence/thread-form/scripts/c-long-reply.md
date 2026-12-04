Mình sẽ bắt đầu từ cách client mở luồng và việc nó làm khi luồng im lặng.

## Chuyện gì đang xảy ra

Server gửi heartbeat mỗi **10 giây**, nhưng `stream.ts` chỉ kết nối lại khi có sự kiện `error`. Khi máy ngủ, kết nối TCP rơi vào trạng thái nửa mở: trình duyệt không thấy lỗi, nên client chờ mãi.

Hai vấn đề nhỏ làm tình hình tệ hơn:

- `backoff.ts` đặt lại độ trễ sau mỗi tin, nên server chập chờn bị thử lại ở tốc độ tối đa.
- Store của sidebar bỏ qua các sự kiện `session.updated` đến trước lần tải danh sách đầu tiên.

### Cách sửa

Coi im lặng là lỗi. Nếu 25 giây không có sự kiện hay heartbeat, đóng luồng và kết nối lại có backoff:

```ts
const QUIET_MS = 25_000

function watchdog(stream: EventStream, reconnect: () => void) {
  let timer = setTimeout(fire, QUIET_MS)
  function fire() {
    stream.close()
    reconnect()
  }
  return () => clearTimeout(timer)
}
```

Mình đã chạy lại bộ test: các case còn lại đều xanh.

