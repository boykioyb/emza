# Shared agent rules
Áp dụng cho Claude, Codex và mọi agent. Đọc CLAUDE.md và docs/delivery/milestones.md. Goal và acceptance không được tự thay đổi. Task phải có scope, output, evidence, dependencies và stop conditions. Dùng worktree riêng khi song song; không ghi đè thay đổi của người khác. Không tự nâng quyền, chi phí hoặc sửa policy. Không đưa secret vào context. Ưu tiên deterministic tools, context tối thiểu, báo cáo có cấu trúc. Giữ nguyên lịch sử, checkpoint và audit. Mọi thay đổi phải test và review; cập nhật STATUS.md.

## Engineering contract
Follow docs/engineering/README.md and all applicable standards. No forbidden dependency edges, unbounded execution, secret leakage, or unverified completion. Run relevant CI gates; report actual results. Follow repository-layout.md and review-checklist.md. Do not scaffold future milestones unnecessarily.
