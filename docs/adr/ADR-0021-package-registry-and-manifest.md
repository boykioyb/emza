# ADR-0021: Package registry và manifest `emza.toml` v1

- **Status:** proposed (chờ Security duyệt qua `review.md`; Q6, Q12, Q15 lấy mặc định của kế hoạch, owner duyệt run 2 ngày 2026-12-03)
- **Owner:** TL · người thực thi: Dev-2 · người duyệt: Security
- **Ngày:** 2026-12-03
- **Nguồn:**
  - `docs/delivery/runs/M2/run2/plan.md` mục 5.4, 5.5 và 12 (Q6, Q12, Q15); `break-task.md` dòng R2-40 đến R2-45.
  - [ADR-0008](ADR-0008-plugin-isolation-wasm-vs-process.md) (process hay WASM), [ADR-0015](ADR-0015-m0-convention-resolutions.md) #4, #7, #9, #13, [ADR-0016](ADR-0016-delivery-priority-exception-ui-slice.md) #4.
  - `docs/engineering/plugin-conventions.md`, `docs/architecture/threat-model.md` (T02, T16), `docs/poc/results/P13.md`.
- **Không đổi:** ADR-0008 vẫn mở: mô hình cách ly (process hay WASM) chưa chốt. ADR này chỉ định nghĩa gói và vòng đời, không đặt sandbox.
- **Chưa có trong ADR này (có chủ ý):** kiểm chữ ký, marketplace, import archive, rollback gói, gán gói cho bot/project (M4), mô hình remote (M5).

## Context
- M2 cần cài, bật, tắt, cập nhật, gỡ một gói provider, và để daemon chọn provider theo gói thay vì so chuỗi `"mock"` đang viết cứng (`apps/server/src/wiring.rs`).
- P13 đã chứng minh mô hình manifest, grant tách khỏi cài đặt, deny mặc định và quarantine khi gói lỗi. P13 là guest WASM; gói M2 là **process** (provider chạy qua SDK stdio). Mô hình manifest được chép có chọn lọc, phần runtime thì không.
- Gói process chạy với quyền của người dùng. P08 (sandbox) vẫn Unknown. Vì vậy cài một gói **là** cho phép chạy mã của gói với quyền người dùng; ADR này không giả vờ khác.
- Plugin không truy cập DB trực tiếp (ADR-0015, `plugin-conventions.md`). Với gói process việc này **chưa chặn được** ở mức hệ điều hành (cùng uid đọc được file SQLite): Unknown, ghi rõ ở mục "Chưa biết".

## Phương án

### Chỗ đặt registry
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Manifest, staging và vòng đời trong `plugin-host`; trạng thái lưu qua port `PackageRegistry` (adapter ở `storage`) | Đúng ADR-0015 #4, #13 và luật "plugin-host không phụ thuộc storage"; P13 đã thử mô hình | `plugin-host` lớn thêm |
| B | Crate `registry` riêng | Tách rõ | Crate gần như rỗng; thêm node và cạnh vào graph |
| C | Danh sách đường dẫn trong cấu hình | Rẻ nhất | Không có hash, grant, vòng đời |

**Chọn A.**

### Định dạng và danh tính
| Chủ đề | Chọn | Bỏ | Lý do |
|---|---|---|---|
| Định dạng manifest | TOML (`emza.toml`, như P13 và `plugin-conventions.md`) | JSON | Người viết tay được; có chú thích; thư viện đã kiểm offline |
| `id` | `<publisher>/<name>`, mỗi nhãn kebab-case 1 đến 32 byte | reverse-domain (`org.fixture.reader` của P13) | Chốt "chọn canonical ở M0" của `plugin-conventions.md`; ngắn, dùng làm namespace settings được |
| Khoảng SDK | khoảng SemVer (`semver::VersionReq`) so với số SDK của host | số nguyên đơn (P13: `sdk = 1`) | Cho phép host và gói lệch nhau có kiểm soát |
| Cập nhật tăng quyền | **fail-closed**: gói sang `pending_approval`, không chạy | giữ bản cũ chạy tới khi duyệt | Một bản cũ còn chạy khi bản mới chờ duyệt cần hai thư mục sống và hai bộ grant; lỗi ở đó là lỗi leo quyền |

## Quyết định

### 1. Manifest `emza.toml`, `manifest_version = 1`
Parser nằm ở `crates/plugin-host/src/package/manifest.rs`. Văn bản manifest là dữ liệu **chưa ký, không tin cậy**: parse chỉ trả lời "đây có phải manifest v1 hợp lệ mà host hiểu không".

| Trường | Bắt buộc | Quy tắc |
|---|---|---|
| `manifest_version` | có | số nguyên, đúng `1`; số khác → `manifest_version_unsupported` |
| `id` | có | `<publisher>/<name>`; mỗi nhãn `[a-z][a-z0-9-]*`, không `--`, không kết thúc bằng `-`, ≤ 32 byte. Publisher `emza` dành riêng cho gói first-party nạp từ thư mục built-in (mục 5) |
| `version` | có | SemVer đầy đủ, ≤ 64 byte |
| `sdk` | có | khoảng SemVer phải **chứa** số SDK của host (`SDK_PROTOCOL_VERSION`, hiểu là `N.0.0`), nếu không → `sdk_incompatible`; khoảng không giới hạn (`*`) bị từ chối |
| `type` | có | nhãn kebab-case; chỉ `provider` chạy được ở M2, loại hợp lệ khác → `type_unsupported` (không giả hỗ trợ) |
| `provider_name` | có khi `type = "provider"` | nhãn kebab-case: tên process công bố ở `hello.provider`. Daemon chỉ nhận phiên khi hai chuỗi bằng nhau; đây là ánh xạ id gói ↔ `hello.provider` mà R2-44 cần, thay cho so chuỗi cấu hình |
| `channels` | có | mảng không rỗng, giá trị `dev`, `test`, `stable`, không trùng. Là điều kiện **thứ hai** (AND) sau cổng build/profile (ADR-0015 #7); không bao giờ thay cổng đó |
| `entrypoint` | có | đường dẫn tương đối trong gói; phải có trong `files` |
| `description` | không | ≤ 500 byte, không ký tự điều khiển |
| `capabilities` | không | mảng tên chấm-phân-cách chữ thường (ví dụ `provider.run`), ≤ 64 mục, ≤ 64 byte mỗi mục, không trùng. Danh mục capability có nghĩa gì do host định nghĩa ở M3 trở đi; M2 chỉ so tập hợp để phát hiện tăng quyền |
| `settings` | không | mảng bảng, ≤ 64 mục, `key` duy nhất. Mỗi mục: `key`, `kind` (`integer` với `min`/`max`/`default`, `boolean` với `default`, `text` với `max_len` ≤ 4096 và `default`), `apply_mode` (`instant`, `next_request`, `next_run`, `restart`), `description` tùy chọn. `plugin-host` chỉ parse thành struct riêng; chuyển thành khai báo của `crates/settings` do composition root làm (capability crate không phụ thuộc nhau, ADR-0015 #9). Khóa được host gắn tiền tố `<id>/` |
| `files` | có | mảng `{ path, sha256 }`, 1 đến 256 mục, `path` duy nhất, `sha256` là 64 chữ hex thường. Không chứa chính `emza.toml` |
| `signature` | không | `{ algorithm, key_id, value }`: **chỉ parse và chặn kích thước, không kiểm** (M10-01). Có chữ ký không làm gói đáng tin hơn ở M2 |

- **Đường dẫn tương đối** (`entrypoint`, `files[].path`): dấu `/`, mỗi thành phần không rỗng, không `.`/`..`, không bắt đầu bằng `/`, không chứa `\`, `:`, NUL hay ký tự điều khiển, ≤ 255 byte. Symlink là câu hỏi của hệ thống file, do staging kiểm (R2-43), không quyết được từ văn bản.
- **Khóa lạ** ở mọi bảng đã biết không làm hỏng parse mà **trả về dưới dạng cảnh báo** (`UnknownKey(đường dẫn)`, tối đa 32 mục rồi `WarningsTruncated`), để không im lặng. Đây là hướng tiến hóa: trường mới thêm vào v1 không phá host cũ.
- **Giới hạn:** manifest ≤ 64 KiB (PROVISIONAL, chưa đo). Độ sâu lồng do bộ parse TOML giới hạn. Mọi lỗi có mã ổn định (`manifest_too_large`, `manifest_not_utf8`, `manifest_syntax`, `manifest_missing_field`, `manifest_invalid_field`, `manifest_version_unsupported`, `type_unsupported`, `sdk_incompatible`) và thông điệp không chép nội dung manifest.

### 2. Toàn vẹn và băm
- `files[].sha256` là SHA-256 từng file. **Digest gói** = SHA-256 của chuỗi UTF-8:
  - dòng `emza-package-v1`;
  - dòng `manifest <sha256 của byte emza.toml>`;
  - với mỗi file sắp theo `path` (so byte): dòng `<path> <sha256>`.
- Mỗi dòng kết thúc bằng `\n`. Thư mục cài là `packages/<digest>`; tên thư mục là nội dung.
- Staging (R2-43) copy vào vùng 0700, tính hash **sau** khi copy, đổi tên nguyên tử sang thư mục băm, và chạy từ thư mục đã băm (chống TOCTOU). Hash chỉ là **toàn vẹn**, không phải tin cậy (`security.md`: "signatures integrity not trust").

### 3. Máy trạng thái vòng đời
Trạng thái của một gói: `installed`, `enabled`, `disabled`, `pending_approval`, `quarantined`; `uninstalled` là trạng thái cuối (dòng và thư mục bị xóa, không còn hàng).

| Trạng thái | Sự kiện → trạng thái mới |
|---|---|
| (chưa có) | `install` hợp lệ → `installed` |
| `installed` | `enable` kèm grant của người dùng → `enabled`; `uninstall` → `uninstalled` |
| `enabled` | `disable` → `disabled`; `update` không thêm capability → `enabled` (bản mới thay bản cũ); `update` thêm capability → `pending_approval`; `quarantine` (N lỗi liên tiếp) → `quarantined`; `uninstall` → `uninstalled` |
| `disabled` | `enable` (grant vẫn đúng) → `enabled`; `update` thêm capability → `pending_approval`, không thêm → `disabled`; `uninstall` → `uninstalled` |
| `pending_approval` | `approve` bởi người dùng → trạng thái trước khi cập nhật (`enabled` hoặc `disabled`) cùng grant mới; `reject` → bản cũ, trạng thái trước; `uninstall` → `uninstalled` |
| `quarantined` | `release` bởi người dùng → `disabled` (rồi `enable` tường minh); `uninstall` → `uninstalled`. **Không tự bật lại** |

- Mọi cặp (trạng thái, sự kiện) ngoài bảng bị từ chối với lỗi rõ, không đổi gì. Máy trạng thái là enum ở domain/application (không cờ boolean tổ hợp); R2-42 cài đặt và kiểm vét cạn ở pha test.
- **Installed ≠ authorized.** `enable` cần grant do **người dùng** cấp; gói không tự cấp, không tự duyệt và không đổi trạng thái của chính nó: provider không có lệnh nào trong `HostCommand`/`ProviderEvent` chạm registry (kiểm ở R2-45).
- **Tăng quyền (`pending_approval`):** "tăng" nghĩa là tập `capabilities` mới **không là tập con** của tập đã được duyệt (hàm `added_capabilities` của parser). Cập nhật tăng quyền **không chạy** cho tới khi người dùng duyệt (fail-closed, mục Phương án). Bản cũ được giữ trong thư mục của nó cho `reject`. Khi người dùng duyệt, grant ghi lại đúng tập capability đã hiển thị cho họ.
- **Quarantine:** N lỗi provider liên tiếp (ngưỡng PROVISIONAL, đặt ở R2-43; bộ đếm lưu bền qua restart daemon ở R2-42) → `quarantined`.
- **Gỡ:** xóa thư mục và dòng của gói; settings của namespace gói được **giữ** và đánh dấu mồ côi, không xóa im lặng (`plugin-conventions.md`).

### 4. Mô hình tin cậy ở M2
- **Gói process = mã tin cậy ngang người dùng** cho tới khi có sandbox (ADR-0008 #1; P08 Unknown). Không tuyên bố cách ly.
- **Kênh (Q6, mặc định):** chỉ cài và chạy gói ở kênh `dev`/`test`. Kênh `stable` **từ chối** `package.install` cho tới M10-01 (chữ ký và đánh giá quyền). Hệ quả: trên `stable` daemon **giữ đường env hiện có** (`EMZA_PROVIDER` + `EMZA_PROVIDER_PROGRAM`) vì mọi gói M2 đều không ký (Q15); R2-44 làm phần này.
- **Cổng build/profile** "mock chỉ ở dev/test" (ADR-0015 #7) **không được nới**: `channels` của manifest chỉ là điều kiện AND thứ hai, vì manifest là dữ liệu chưa ký.
- **Publisher `emza`** dành riêng: chỉ nạp từ thư mục built-in do binary xác định (seed lúc build/khởi chạy dev, vì hash binary đổi mỗi lần build); **không** cài được qua wire.
- **Authority cài qua wire:** người gọi là **peer cùng uid** trên UDS (`package.list | install{path} | enable | disable | uninstall`). Đường dẫn do client chọn chỉ hợp lệ trong mô hình local một người dùng. **Mô hình remote (mTLS, nhiều người dùng, node khác) phải xét lại ở M5**: đường dẫn trên máy client không có nghĩa trên daemon từ xa, và authority không còn là uid. Ghi nhận ở đây, chưa thiết kế.
- **Người duyệt** (enable, approve, release) là người dùng đã xác thực qua kết nối, không phải gói.
- **Chữ ký:** parse, không kiểm. M10-01 mới quyết "ai được tin".

### 4a. Chọn provider qua registry và wire `package.*` (R2-44, quyết định thực hiện)
- **Kênh.** `dev`/`test`: `EMZA_PROVIDER` là **id gói** (mặc định là gói built-in đánh dấu `dev_default`, hiện là `emza/mock-provider`); daemon seed gói built-in, gọi `PackageService::launch_spec` **một lần** lúc khởi động (nó băm lại tới 256 MiB) và chạy entrypoint từ thư mục đã băm `<db>.packages/packages/<digest>/`. `stable`: giữ đường env (`EMZA_PROVIDER` + `EMZA_PROVIDER_PROGRAM`), không đọc registry. `EMZA_PROVIDER_PROGRAM`/`EMZA_PROVIDER_ARGS` bị từ chối ở dev/test (một cách nói "chạy gì" là đủ). Kênh nào ngoài `dev`/`test` đều coi là `stable`.
- **Cổng "dev/test only" không nới.** Cổng là **kênh của daemon** (giá trị `EMZA_CHANNEL` lúc khởi động, như trước R2-44); `channels` của manifest chỉ là điều kiện AND thứ hai. Trên `stable`, `EMZA_PROVIDER` trùng id hoặc `provider_name` của một gói built-in đánh dấu `dev_test_only` bị từ chối (`provider_disabled`, thoát 78); danh sách lấy từ bảng built-in, không so chuỗi cứng. Binary mock vẫn tự từ chối khi `EMZA_CHANNEL` không phải dev/test (lớp thứ hai). **Chưa có cổng lúc build** (cargo feature/profile): kênh là giá trị runtime, như trước; ghi là Unknown nếu cần cổng mạnh hơn.
- **Ánh xạ id gói ↔ `hello.provider` (chốt).** Id gói (`<publisher>/<name>`) là danh tính trong registry; `provider_name` trong manifest là chuỗi tiến trình công bố ở `hello.provider`. Daemon lấy `provider_name` từ `launch_spec` (đọc từ **thư mục đã băm**, không từ cấu hình) và chấp nhận phiên chỉ khi `hello.provider` bằng đúng chuỗi đó, nếu không thoát 78 `provider identity differs from configuration`. Hai gói không bị cấm trùng `provider_name`; danh tính ở mọi chỗ khác là id gói. Trên `stable`, `EMZA_PROVIDER` vẫn là chuỗi so với `hello.provider` như trước.
- **Mock là gói first-party `emza/mock-provider`.** Template `packages/providers/mock/emza.toml` (hash là 64 số 0) được biên dịch vào daemon (`include_str!`); lúc khởi động dev/test daemon đọc binary mock, thay hash thật (từ chính các byte sẽ ghi), dựng thư mục nguồn tạm 0700 `<db>.packages/seed-*` (manifest + bản sao binary), và gọi `PackageService::install(.., Origin::BuiltIn, ..)`; thư mục tạm bị xóa sau đó (và quét lúc mở nếu crash). Danh sách `BUILT_INS` là chỗ duy nhất liệt kê gói built-in: M3 thêm `emza/claude-code`, `emza/codex` bằng một dòng. Publisher `emza` chỉ vào bằng đường này; `package.install` qua wire từ chối `package_reserved_publisher`.
- **Seed idempotent theo digest và ghi nhận trạng thái người dùng để lại.** Chưa có: install rồi enable với grant = `capabilities` của manifest; audit `actor = builtin:daemon`, `correlation_id = builtin-dev-test` (đây là chỗ ghi "grant built-in, dev/test"; `PackageAudit` chỉ có hai trường). Có ở `installed` (crash giữa install và enable): gỡ rồi làm lại. Có ở `enabled`/`disabled`: `update` lên binary mới (cùng digest thì `E_ALREADY_EXISTS` được coi là đã seed), thư mục của phiên bản cũ bị xóa nếu không có pin; **gói `disabled` được bật lại** (grant = capability của manifest, cùng audit built-in): một `package.disable` lên gói built-in chỉ kéo dài tới lần khởi động kế, vì daemon thoát 78 thì không còn ai để bật lại và DB dev mặc định (`~/.emza/emza.sqlite`) chứa cả thread và run. Gói người dùng cài qua wire không bị seed đụng tới: `disabled` thì giữ `disabled` và, nếu được chọn làm provider, daemon thoát 78 "not enabled". Có ở `quarantined` hoặc `pending_approval`: không đụng, daemon thoát 78 với lý do. Hệ quả: khi mẫu manifest đổi capability, bản build mới rơi vào `pending_approval` và cần người dùng duyệt; wire chưa có `package.approve` nên cách thoát duy nhất là xóa DB dev. Điểm này Security cần quyết (tự duyệt capability của gói built-in cùng build có chấp nhận được không).
- **Wire (hợp đồng 15).** `package.list|install|enable|disable|uninstall`; actor là `uid:<peer uid>` đọc từ socket (không có trên wire). `list` tối đa 50 gói (mặc định 20) và bị cắt cho vừa frame 64 KiB (cursor là id gói cuối còn giữ). `install` chỉ nhận `path` tuyệt đối ≤ 1024 byte ở dev/test (stable: `package_install_disabled`, kiểm trước khi nhìn path). Lỗi: một câu cố định cho mỗi mã `package_error::*`, không bao giờ chép `Display` của `InstallError`/`PortError` (chúng có thể chứa đường dẫn tương đối của gói hay chữ của hệ điều hành). `enable` có `grant` (rỗng = giữ grant hiện có). Chưa có `update`, `approve`, `reject`, `release` trên wire.
- **Settings của gói.** Khóa luôn là `<publisher>.<name>.<key của manifest>` do host dựng, nên gói **không thể** khai báo khóa ngoài namespace của mình; `SettingDecl::validate` còn kiểm `OwnerMismatch`. Ánh xạ: `integer` thành `Int{min,max}`, `boolean` thành `Bool`, `text` thành `Text{min_chars:0, max_chars:max_len}` (`max_len` của manifest tính byte, `max_chars` tính ký tự: mặc định dài hơn bị manifest từ chối trước); scope `[User]`, `DeviceOnly`, `Normal`, `Override`, không khóa; `restart` thành `SessionRestart` (lưu, trả `not_applied`). Đăng ký **tất cả hoặc không** (một khai báo hỏng thì gói không khai báo gì, có log cảnh báo, gói vẫn chạy). Đăng ký khi `enable` và, lúc khởi động, cho mọi gói `enabled` (đọc manifest từ thư mục băm bằng `read_manifest`, không băm lại). **Gỡ hoặc tắt gói bỏ khai báo khỏi registry nhưng giữ giá trị đã lưu (mồ côi): `settings.get_effective` lúc đó trả `setting_unknown`; bật hoặc cài lại gói thì giá trị cũ hiện lại.** `approve`/cập nhật chưa có trên wire nên chưa phải đăng ký lại sau cập nhật.
- **Authority qua wire** là peer cùng uid (như mục 4); mô hình remote vẫn để M5.
- **`EMZA_MOCK_SCENARIO`** ra khỏi allowlist production (`ALLOWED_ENV`); chỉ qua `allowlisted_for(true, ..)` khi kênh là dev/test (`DEV_TEST_ENV`). Mock đọc nó như scenario mặc định (cờ `--scenario` thắng; không có thì `usage`), nên daemon không còn chuỗi `usage` hay `mock` nào trong đường chọn (test quét G10).
- **Chưa làm / Unknown.** `launch_spec` tới `exec` vẫn có cửa sổ TOCTOU với tiến trình cùng uid (không sandbox, ADR-0008). Daemon chưa gọi `report_provider_failure/success` nên quarantine chưa kích hoạt từ runtime. `SpawnSpec` chưa có working directory (`LaunchSpec::dir` chưa dùng). Thư mục `retired` của gói người dùng chưa có GC.

### 5. Việc để lại cho các bước sau
| Bước | Việc |
|---|---|
| R2-42 | bảng `package`, `package_version`, `package_grant`, `package_pin`; port `PackageRegistry`; CAS theo `version`; audit; migration v9 |
| R2-43 | staging, cài, bật/tắt, cập nhật, gỡ, quarantine, dọn staging dở |
| R2-44 | daemon chọn provider theo gói ở dev/test; wire `package.*`; seed gói `emza/mock-provider`; đăng ký settings của gói; đưa `EMZA_MOCK_SCENARIO` ra khỏi allowlist production (**đã làm**, xem mục 4a) |
| R2-45 | test bảo mật SEC-P-01 đến P-12 |

## Hệ quả
- `plugin-host` thêm hai dependency: `toml` 0.9.8 (tắt `display`/`preserve_order`) và `semver` 1.0.28, ghi trong khối `deps external` của `dependency-graph.md`. `sha2` cho `plugin-host` chưa thêm: staging (R2-43) mới cần.
- Manifest v1 có thêm hai trường so với kế hoạch gốc: `provider_name` (ánh xạ `hello.provider`) và `manifest_version` (đường tiến hóa).
- `docs/engineering/plugin-conventions.md` được thỏa: id canonical `<publisher>/<name>`, namespace settings theo id, không xóa dữ liệu người dùng im lặng.

## Chưa biết (không tuyên bố)
- **Ngăn plugin đọc DB trực tiếp:** với process cùng uid chưa chặn được khi chưa có sandbox. Unknown.
- **Ngưỡng quarantine, trần số file và kích thước file:** PROVISIONAL, chưa có số đo.
- **Hành vi bộ parse TOML với input rất lồng hoặc rất lớn trong giới hạn 64 KiB:** chưa kiểm bằng bảng ca bẩn; làm ở pha test (R2-41).
- **Quản lý khóa chữ ký, thu hồi, typosquat (T16):** M10-01.
