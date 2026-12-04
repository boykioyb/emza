# Font của bên thứ ba trong Emza

Emza nhúng hai họ font qua crate `rune-theme-opencode` (Rune, rev `71add23`, ADR-0026). Cả hai theo **SIL Open Font License 1.1**: được dùng, nhúng và phát hành cùng phần mềm, không bán riêng font, giữ nguyên thông báo bản quyền và nội dung license.

| Font | File trong binary | Bản quyền | License |
|---|---|---|---|
| Inter (variable) | `InterVariable.ttf` | Copyright (c) 2016 The Inter Project Authors (https://github.com/rsms/inter) | SIL OFL 1.1 |
| IBM Plex Mono | `IBMPlexMono-Regular.ttf`, `IBMPlexMono-Medium.ttf` | Copyright © 2017 IBM Corp., Reserved Font Name "Plex" | SIL OFL 1.1 |

Nội dung license nằm cạnh font trong crate theme (`themes/opencode/assets/fonts/Inter-LICENSE.txt` và `IBMPlexMono-LICENSE.txt`, repo `anomalyco/rune` ở rev đã pin). `cargo deny` chỉ quét license của crate (MIT), không quét asset, nên file này là chỗ ghi.

**Việc cho bản phát hành (chưa làm):** bản cài đặt phải kèm hai file license trên (ví dụ trong màn "About" hoặc thư mục `licenses/` của gói). Chưa có bản phát hành ở M2, nên chưa có chỗ để kèm; gắn vào đầu mục phát hành của M5.
