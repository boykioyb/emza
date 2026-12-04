# Tích hợp lần 20 · `m2/integration` (2026-12-04)

TL (session cha thay TL). Gộp ba việc:
- hạ tầng localization M3-T21 của làn UI;
- đợt 2 của M2 run 2: storage v8 đến v10, settings wire, vòng đời gói;
- các điểm của kế hoạch M3 phải chốt trước khi code storage M3.

Người viết code là subagent sonnet, theo [ADR-0028](../../../../../adr/ADR-0028-features-first-then-tests.md): code trước, test acceptance dồn về pha test.

## Gộp gì
| Nhánh nguồn | Commit nguồn | Commit merge | Nội dung |
|---|---|---|---|
| `m3/i18n` | `5d7395f` | `33f3aa6` | M3-T21: `t(key)` tra locale đang chọn, thiếu thì `en`; catalog VI/JA/EN; chọn ngôn ngữ trong cài đặt, tạm lưu ở `prefs` của desktop |
| `m2/r2-store` (cắt từ `cfbdffa`) | `6e48e4e`, `0b8d970`, `85e794c`, `23a74f9`, `1fefabe` | `f5e1b7d` | R2-21 (v8 `setting_value`, port `SettingsRepository` có CAS), R2-42 (v9 registry gói, port `PackageRegistry`, máy trạng thái thuần), R2-32 (v10 vault, FTS5, port `VaultRepository`), mã lỗi mở DB `E_DB_CORRUPT`, `E_DB_ACCESS`, `E_MIGRATION` |
| `m2/r2-settings-wire` (cắt từ `6e48e4e`) | `f088223`, `6622016` | `51b6e55` | R2-22: `SettingsService`, hợp đồng 14 (`settings.get_effective`, `settings.set`, `settings.reset`), route transport với actor là uid của peer, hàm client; daemon phục vụ `emza.core.locale` |
| `m2/r2-pkg-lifecycle` (cắt từ `0b8d970`) | `3c1a9d1` | `3309c20` | R2-43: staging, cài, vòng đời gói trong plugin-host (`PackageStore`, `install_dir`, `PackageService`, `launch_spec`) |

- **Commit của session cha:**
  - `e302414`: ADR-0033 chốt key locale là `emza.core.locale`. Chọn "Tự động" nghĩa là scope `User` không có giá trị, và gửi `settings.reset`.
  - `5fc061d`: ADR-0032 mục 10 đến 12 và ADR-0029 mục 5:
    - liên kết membership với account;
    - bảng `run_snapshot`;
    - health theo session;
    - break-task M3 T05, T06, T07, T10, T11, T15 sửa cho khớp.
  - `6622016` trên nhánh R2-22: nối daemon (giải thích ở mục dưới).
  - `fa8523f`: sửa comment ánh xạ mã lỗi mở DB.
- **Xung đột:** không có. `Cargo.lock` và `dependency-graph.md` do git tự gộp. Sau mỗi lần gộp `cargo clippy --workspace --all-targets -D warnings` đều exit 0.
- **Tác giả:** mọi commit là `boykioyb`, không có trailer.

## Session cha duyệt trước khi gộp
- **R2-22:**
  - **Bị chặn ở bước nối daemon.** Subagent không nối được vì brief của session cha cấm sửa `apps/server/src/wiring/worker.rs`, để tránh đụng chuỗi storage.
  - **Session cha tự nối trên nhánh R2-22** (`6622016`):
    - module `wiring/settings.rs` (subagent đã viết sẵn);
    - trường `settings` của `Wiring`;
    - method `settings` 9 dòng trong `impl Backend for LocalBackend`, đi qua `Worker::call` như mọi lệnh khác.
  - **Kiểm khói trên daemon thật với DB tạm.** Bảy lệnh trả đúng:
    - đọc khi chưa đặt: `vi`, nguồn `default`;
    - đặt `ja`, rồi đọc lại;
    - giá trị lạ: `setting_invalid_value`;
    - scope `project`: `setting_scope_not_allowed`;
    - reset;
    - key lạ: `setting_unknown`.

    Bảng `audit_event` có hai dòng, actor `uid:501`.
  - **Logic service** (lock, chặn làm rộng quyền khi `set` và `reset`, CAS) đọc lại khớp ADR-0011 mục 3, 5, 6. Chưa có test service (pha test).
- **R2-43:**
  - **Cài đặt và staging:**
    - staging qua bản sao, rồi băm lại chính bản sao;
    - mở file bằng `O_NOFOLLOW|O_NONBLOCK`;
    - từ chối symlink, FIFO, file thừa;
    - không ghi đè thư mục đã cài cùng digest;
    - ghi file trước, ghi registry sau.
  - **Chặn theo kênh và publisher:** kênh `stable` từ chối install, enable và launch; publisher `emza` chỉ cài qua `Origin::BuiltIn`.
  - **`launch_spec`:** băm lại, rồi kiểm digest, kênh và entrypoint (đường dẫn canonical nằm trong thư mục gói).
  - Không trả lại.
- **Storage:**
  - **Ba migration:** v8, v9, v10 đều có test migration cùng commit. `SCHEMA_VERSION` lên 10.
  - **Tìm kiếm vault xếp mới nhất trước, không dùng `bm25`.** Lý do: điểm `bm25` dựa trên thống kê của toàn bộ index, nên văn bản ở vault khác vẫn làm lệch thứ tự kết quả nhìn thấy được. Chờ Security xác nhận (ADR-0020).
- **Phụ thuộc:** không thêm crate ngoài mới.
  - `sha2` mở thêm cho `plugin-host`.
  - `unicode-normalization` mở thêm cho `vault`.
  - `serde_json` chuyển từ dev-dependency sang dependency của `emza-protocol` và `emza-settings`; cả hai đã có trong workspace.

  `check-architecture` exit 0.

## Gate (`target/` riêng của worktree này, trên `fa8523f`)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (gồm `cargo deny check`) | 0 | 1071 pass, 0 fail, 5 ignored (cộng mọi dòng `test result`); advisories, bans, licenses, sources ok | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow, attachments PASS | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | 53 PASS; cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |
| `scripts/secret-scan.sh` | 0 | 0 finding | [secret-scan.log](secret-scan.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt); commit được kiểm ở [head.txt](head.txt).

## Giới hạn
- **Trạng thái task:**
  - R2-21, 22, 32, 42, 43 là SUBMITTED: code xong, chưa có test acceptance.
  - R2-44 đang code: daemon chọn provider qua registry, wire `package.*`.
- **Desktop vẫn lưu locale ở `prefs`.** Nó chuyển sang `emza.core.locale` khi làn UI nối `settings.*`.
- **Settings:**
  - Sau `clear` rồi `set`, version quay về 1 (rủi ro ABA của CAS).
  - Một giá trị đã lưu mà không còn hợp với khai báo (ví dụ một lựa chọn bị bỏ) làm `set` và `reset` của key đó báo `setting_internal`, và không gỡ được qua wire.

  Pha test xử lý cả hai.
- **Ổ đĩa đầy lúc mở DB** (`SQLITE_FULL`, retryable) vẫn là `E_STORAGE` và thoát 70. Supervisor khởi động lại có backoff tới khi breaker dừng.
- **Gói:**
  - chưa dọn thư mục phiên bản `retired` không được pin, vì port `PackageRegistry` không liệt kê digest retired;
  - còn cửa sổ TOCTOU giữa `launch_spec` và `exec` với tiến trình cùng uid, vì chưa có sandbox (P08 Unknown).
- **Tiếng Việt trong vault:** FTS5 dùng `unicode61 remove_diacritics 0`. Hành vi với dấu tiếng Việt ngoài một ca khớp đúng là Unknown.
