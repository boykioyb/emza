# Product requirements
## Yêu cầu đã thống nhất
- R01 Rust native + Rune, macOS first; core không phụ thuộc Node/Electron. External CLI được phép. Web runtime tùy chọn còn cần quyết định.
- R02 Desktop chỉ giao việc/review; local, remote server, cluster Mac Mini, hybrid cloud. Đóng client không dừng runtime.
- R03 Mỗi project ít nhất một Leader, một Primary Leader đề xuất; solo bot hoặc team/multi-team. Leader là đầu mối, user có thể trao đổi trực tiếp.
- R04 Bot/Team định nghĩa một lần, reuse nhiều project/thread; membership/context riêng; worker scale theo task.
- R05 Group thread kiểu MausBot; reply, mention, quote, fork, attachments, multi-message, task/changes/artifact/member views.
- R06 Claude Code/Codex qua provider plugin, nhiều account/model, discovery theo engine/account, native resume/compact nếu hỗ trợ, portable handoff.
- R07 Bot tự học, tạo/cập nhật skill và memory cá nhân/bot/project; evidence, version, evaluation, rollback, policy.
- R08 Goal-driven adaptive execution; không bắt user đặt hard token budget mỗi task; tự xử lý blocker, tiếp tục khi có tiến triển; chống loop và giữ quota/chi phí/quyền.
- R09 Vault local-first, isolation, encrypted sync, backup, resource registry; bot truy cập qua gateway.
- R10 Marketplace động cho skill/bot/team/workflow/provider/MCP/plugin/theme/template/knowledge/policy/bundle; Slack/GitHub/Sheets/PM Cockpit/Log Time/Artifact Studio tùy chọn.
- R11 Permission theo bot/project/resource/action; external write nhạy cảm có approval; không bypass qua shell/browser.
- R12 Native adaptive layout, resize/dock/split, file explorer/editor/viewer, multi-tab terminal, remote workbench.
- R13 Execution Inspector progressive disclosure, tool I/O, timing, token, changes, trace, raw events có redaction.
- R14 Settings động, account onboarding, scope/inheritance, effective config, plugin contributions.
- R15 My Work/Inbox/Calendar, reminder và durable scheduler, integration qua plugin.
- R16 Self-development có dev instance cô lập, diagnostics, UI automation, approval update/rollback.
- R17 System health, process lifecycle, cleanup, cache, memory hygiene, archive, recovery, resource governor.

## Non-goals MVP
Không xây public marketplace, HA multi-control-plane, live process migration, cloud autoscaling, full IDE parity, full Office editing, distributed LLM inference hoặc tự huấn luyện trọng số. Không cam kết tương thích mọi provider/Claude Artifact. Không ép team khi solo đủ.

## Thành công
User giao goal từ MacBook, Leader phân công hợp lý, hai node thực thi độc lập, client disconnect không ảnh hưởng, kết quả có test/evidence, quota và quyền được kiểm soát, có thể resume/recover, không mất dữ liệu quan trọng.
