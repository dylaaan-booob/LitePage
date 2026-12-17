# Issue tracker: GitHub

规格和工单均使用 dylaaan-booob/LitePage 的 GitHub Issues，通过 gh 操作。
每次会话首次创建工单前，用 `gh repo view --json nameWithOwner` 核对目标。
若与上述仓库不符，先向用户确认。

## 工单操作

- 发布规格或工单用 `gh issue create --title "..." --body "..."`，多行正文用 heredoc。
- 读取工单用 `gh issue view <n> --json number,title,body,labels,comments`。
- 列表用 `gh issue list --state open --json number,title,body,labels,comments`，按需调整状态和标签筛选。
- 创建子工单用 `gh issue create --parent <parent>`，已有工单用 `gh issue edit <parent> --add-sub-issue <child>`。无法使用子工单时，在子工单正文开头写 `Part of #<parent>`。
- 优先用 GitHub 原生依赖。创建时加 `--blocked-by <n>,<n>`，或用 `gh issue edit <child> --add-blocked-by <blocker>`。无法使用时在正文开头写 `Blocked by: #<n>, #<n>`。
- 用 `gh api repos/{owner}/{repo}/issues/<n> --jq .issue_dependencies_summary.blocked_by` 查询未关闭的前置工单数。正文记录的依赖需逐一核对。所有前置工单关闭后才解除阻塞。
- 评论用 `gh issue comment <n> --body "..."`。修改标签用 `gh issue edit <n>` 配合 `--add-label` 或 `--remove-label`。
- 关闭前先评论说明原因，再用 `gh issue close <n>`。已关闭的工单也单独发表评论。

## Pull requests as a triage surface

**PRs as a request surface: no.**

外部 PR 默认不进入 triage 队列。遇到类型不明的编号，先用 `gh pr view <n>` 判断，再查 Issue。

## Wayfinding operations

- `/wayfinder` 用带 `wayfinder:map` 标签的工单保存 Notes、Decisions so far 和 Fog。
- 每个问题建一个子工单，标签为 `wayfinder:<type>`，类型为 research、prototype、grilling 或 task。无法使用子工单时，在主工单中维护任务列表，并在子工单中标明归属。
- 按主工单中的顺序，选择第一个开放、无阻塞且无人认领的子工单。开始工作前先用 `gh issue edit <n> --add-assignee @me` 认领。
- 完成后评论回答并关闭子工单，在主工单的 `## Decisions so far` 下补充结论摘要和链接。
