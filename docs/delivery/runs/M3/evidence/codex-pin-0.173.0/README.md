# Đo lại quan sát P03 trên bản pin Codex CLI 0.173.0 (2026-12-04)

TL (session cha), theo yêu cầu của owner sau khi chốt pin 0.173.0 (kế hoạch M3 mục 10.2). Mục tiêu: các quan sát O của P03, vốn đo trên 0.167.0, có còn đúng trên bản pin không, và app-server chưa đăng nhập kết nối ra đâu.

**Kết luận:**
- **Mọi quan sát O của P03 dùng trong gói Codex vẫn đúng trên 0.173.0.** `account/read` có thêm hai trường mới, cả hai `null` khi chưa đăng nhập.
- **Egress khác 0.167.0, nguyên nhân là đồng bộ plugin.** Với cấu hình profile mặc định của gói, app-server clone một kho plugin từ GitHub vào profile mỗi lần khởi động. Host thấy được: `github.com` (mọi lần có proxy), `api.github.com` và `chatgpt.com` (chỉ khi `github.com` bị từ chối).
- **Tắt bốn feature flag** (`plugins`, `remote_plugin`, `plugin_sharing`, `skill_mcp_dependency_install`) thì không còn kết nối nào trong khung đo, các RPC trả y như cũ. Owner duyệt tắt sẵn cho profile mới mà gói tạo (mục "Ảnh hưởng tới gói Codex"); bắt profile có sẵn và allowlist egress vẫn chờ Security (P03-F01).

## Cách đo
- **Binary:** `codex-cli 0.173.0`, `~/.codex/packages/standalone/releases/0.173.0-aarch64-apple-darwin/bin/codex`, SHA-256 `c1b28ffe0db1902e6b4e0c8c7df8c028cd0f4509e248ed13e0008bd3923df6f2` (khớp evidence M3-T13).
- **Script:** [probe.py](probe.py), chạy `python3 -I`. Proxy là `poc/P03-codex/scripts/log-proxy.py` của P03 (ghi `CONNECT`, chế độ `log` cho đi tiếp, `deny-all` trả 403), không sửa.
- **Giống gói Codex:**
  - env của con: `PATH`, `LANG`, `TMPDIR`, `CODEX_HOME`; không `HOME` (ca `p03-home-log` thêm `HOME` tạm để so với P03);
  - `config.toml` của profile mới: `cli_auth_credentials_store = "file"` và `[analytics] enabled = false` (hằng của `config.rs`);
  - argv `app-server --strict-config --listen stdio://`;
  - params của request lấy từ `requests.rs`.
- **Chỉ RPC đọc:** `initialize`, `initialized`, `account/read`, `account/rateLimits/read` (có và không có params), `model/list`, `modelProvider/capabilities/read` (có và không có params). Không `thread/*`, `turn/*`.
- **An toàn:**
  - mỗi ca một `CODEX_HOME` tạm, xóa sau ca;
  - `account/read` trả về account thì dừng ngay, không in nội dung (không ca nào chạm điều kiện này);
  - định danh (`userId`, `installationId`, `serverName`) chỉ ghi kiểu dữ liệu, không ghi giá trị.
- **Kết nối:** `lsof -g <pgid> -i TCP` lấy mẫu sau mỗi reply và thêm 3 giây sau reply cuối; với proxy thì đọc log `CONNECT`. Khung đo khoảng 4 đến 6 giây mỗi ca.

| Lệnh | Exit | Kết quả |
|---|---|---|
| `python3 -I probe.py <codex> poc/P03-codex/scripts/log-proxy.py result-default.json` | 0 | 4 ca, đều exit 0: [result-default.json](result-default.json), [run-default.log](run-default.log) |
| `python3 -I probe.py <codex> poc/P03-codex/scripts/log-proxy.py result-features-off.json --cases pkg-direct,pkg-log,pkg-deny --features-off` | 0 | 3 ca, đều exit 0: [result-features-off.json](result-features-off.json), [run-features-off.log](run-features-off.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt). Trước hai lượt trên có 7 lượt thăm dò bằng bản nháp của cùng script (5 lượt cấu hình mặc định, 2 lượt tắt flag), không commit; số liệu của chúng được cộng vào mục egress.

## So với P03 (0.167.0)
| Quan sát | 0.167.0 (P03) | 0.173.0 (lần này) | Loại trên bản pin |
|---|---|---|---|
| `codex login status` với profile tạm | exit 1, "Not logged in" | exit 1, "Not logged in" | O |
| Khung JSON-RPC | không có trường `jsonrpc` | 0 trên 8 frame mỗi ca có `jsonrpc` | O |
| `initialize` | 4 trường `codexHome`, `platformFamily`, `platformOs`, `userAgent` | 4 trường như cũ; `codexHome` đúng profile; `userAgent` bắt đầu bằng `emza/0.173.0` (tên `clientInfo` cộng version CLI) | O |
| `account/read`, chưa đăng nhập | `account:null`, `requiresOpenaiAuth:true` | như cũ, thêm `userId:null`, `workspaceRouting:null` | O |
| `account/rateLimits/read`, chưa đăng nhập | `-32600`, "codex account authentication required to read rate limits" | giống từng byte, cả khi gửi `excludeResetCreditDetails:true` lẫn khi không gửi params | O |
| `modelProvider/capabilities/read` | cần `params:{}`; trả `imageGeneration:true`, `webSearch:true` | như cũ; thiếu params trả `-32600` "Invalid request: missing field \`params\`" | O |
| `model/list`, chưa đăng nhập | 9 entry, mạng bị chặn | 11 entry, `nextCursor:null`, kể cả ca không có kết nối nào (catalog đóng gói sẵn) | O |
| Notification khi chưa làm gì | không ghi nhận | `remoteControl/status/changed` một lần: `status:"disabled"`, `environmentId:null`, `serverName` và `installationId` là chuỗi | O |
| Request ngược từ CLI | không ghi nhận | không có | O |
| `HOME` | P03 luôn đặt `HOME` tạm | không có `HOME` vẫn chạy đúng mọi RPC trên; ca có `HOME` tạm không ghi file nào vào `HOME` | O (cho các RPC này) |
| `--strict-config` với `[analytics] enabled = false` | chạy được | chạy được; cả bảng `[features]` cũng được nhận | O |
| stderr | | 0 dòng ở mọi ca | O |

**Hệ quả cho bộ phân loại lỗi của gói:** lỗi thiếu `params` cũng mang mã `-32600` nhưng câu không phải auth. Đây là bằng chứng trên bản pin rằng mã `-32600` đứng riêng không có nghĩa là auth, đúng như `classify.rs` đang ghép mã với cụm "authentication required".

## Egress (chưa đăng nhập)
| Cấu hình profile | Lượt | Kết quả trong khung đo |
|---|---|---|
| Mặc định của gói, proxy `log` | 5 (3 thăm dò, 2 lượt cuối) | mỗi lượt 2 `CONNECT` tới `github.com:443`; không `chatgpt.com` |
| Mặc định của gói, proxy `deny-all` | 2 (1 thăm dò, 1 lượt cuối) | `github.com`, rồi `api.github.com`, rồi `chatgpt.com`, cả ba bị từ chối; RPC vẫn đúng, exit 0 |
| Mặc định của gói, không proxy | 2 (1 thăm dò, 1 lượt cuối) | một kết nối TCP trực tiếp tới cổng 443 mỗi lượt (`57.155.223.240` ở lượt thăm dò, trùng IP phân giải của `github.com` lúc đó; `20.6.7.17` ở lượt cuối, chưa xác định host) |
| Tắt 4 flag | 5 (2 thăm dò, 3 lượt cuối: không proxy, `log`, `deny-all`) | 0 kết nối, 0 `CONNECT`; RPC như cấu hình mặc định |

- So với P03-F01 (0.167.0): ở đó mọi lượt đều thấy `chatgpt.com:443` và `github.com:443` ngay sau `initialize`. Ở 0.173.0, `chatgpt.com` chỉ xuất hiện 2 trên 9 lượt cấu hình mặc định, cả hai đều là lượt `deny-all`. Không kết luận được rằng 0.173.0 thôi gọi `chatgpt.com`: có thể đó là đường dự phòng khi GitHub bị chặn, hoặc là kết nối mở muộn hơn khung đo.
- `HTTPS_PROXY` vẫn được tôn trọng: ở các lượt có proxy, `lsof` không thấy kết nối trực tiếp nào ngoài kết nối tới proxy.
- Kết quả tắt flag gắn với **cả bộ 4 flag**, chưa tách được flag nào gây ra kết nối. "0 kết nối" chỉ đúng cho khung đo khoảng 4 đến 6 giây và các RPC đọc ở trên; một lượt có suy luận thật vẫn cần mạng.
- Tên 4 flag lấy từ `codex features list` của 0.173.0 chạy trên profile tạm với proxy trỏ vào cổng đóng. Trạng thái mặc định: `plugins`, `remote_plugin`, `plugin_sharing`, `skill_mcp_dependency_install` đều `stable` và bật.

## App-server ghi gì vào profile (cấu hình mặc định, chưa đăng nhập)
- `installation_id` (chuỗi 36 ký tự, một UUID mỗi profile; cũng là `installationId` trong notification `remoteControl/status/changed`).
- Năm SQLite: `goals_1`, `logs_2`, `memories_1`, `queue_1`, `state_5`.
- `skills/.system/`: 53 file skill hệ thống (có cả script Python và JavaScript), bung từ binary; vẫn có khi tắt 4 flag và khi không có mạng.
- `.tmp/plugins-clone-*`: một kho git clone nông, dở dang lúc đóng app-server (ở lượt thăm dò còn `shallow.lock` và một `tmp_pack_*`); chỉ có khi đồng bộ plugin bật và `github.com` đi qua được.

## Ảnh hưởng tới gói Codex (M3-T13)
- **Đã sửa cho profile mới (owner duyệt, 2026-12-04).** Trước đó `config.toml` mà gói tạo cho profile mới để đồng bộ plugin bật, nên mỗi lần gói khởi chạy app-server, profile của account được clone thêm mã từ GitHub. Nay hằng `PROFILE_CONFIG` trong `packages/providers/codex/src/config.rs` có thêm bảng `[features]` tắt bốn flag (`PLUGIN_FLAGS_OFF`).
  - Nội dung hằng trùng từng byte với `config_toml` của [result-features-off.json](result-features-off.json), tức đúng cấu hình đã chạy trên binary 0.173.0 thật: `--strict-config` nhận, 0 kết nối trong 3 ca.
  - Test mới: `a_new_profile_turns_plugin_sync_off_and_analytics_off`, `an_existing_profile_with_plugin_sync_on_is_kept_not_refused`; `tests/spawn.rs` kiểm file mà adapter thật ghi ra có bảng `[features]`.
- **Chưa quyết, thuộc M3-T14 và Security:**
  - có bắt profile có sẵn phải tắt (như gói đang bắt dòng auth store) hay không; hiện profile có sẵn bật plugin vẫn được giữ nguyên;
  - allowlist egress cho 0.173.0 (P03-F01).
- Notification `remoteControl/status/changed` rơi vào nhánh đếm notification lạ của `adapter.rs`, chỉ đếm theo tên method, không ghi `params`. Nhờ vậy `installationId` không lọt vào log.
- Adapter chỉ đổi kết quả `account/read` thành `LoginState`, không chuyển object `account` hay `userId` ra ngoài (`adapter.rs`, hàm xử lý `account/read`).

## Chưa biết (U)
- Kho plugin nào được clone: `.git/config` của bản clone dở không có URL remote, nên không ghi tên kho.
- Tiến trình nào chạy clone (dấu hiệu là `git` CLI vì có file `hooks/*.sample`), và nó có sống lâu hơn app-server không. Điều này ảnh hưởng tới việc dọn cả nhóm tiến trình bằng `killpg` (T05-F01).
- Năm SQLite trong profile chứa gì khi đã đăng nhập (log và memory phía CLI, nằm ngoài redactor của Emza, M3-T09).
- Egress khi đã đăng nhập và khi có lượt suy luận thật; kết nối mở sau khung đo.
- Hành vi của `thread/*`, `turn/*` thật: vẫn PROVISIONAL-mock.
