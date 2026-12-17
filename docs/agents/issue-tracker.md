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
- 用 `gh issue view <n> --json blockedBy` 读取 GitHub 原生依赖，逐一核对正文中补充的依赖，建立初始任务图。执行 `implement-spec` 时，主 Agent 跟踪本次已合入集成分支的工单，每次合入后重新判断哪些工单可以开始。本次实施范围内的前置工单合入集成分支后即解除相应阻塞，范围外的阻塞项仍以 GitHub 上的关闭状态为准。
- 评论用 `gh issue comment <n> --body "..."`。修改标签用 `gh issue edit <n>` 配合 `--add-label` 或 `--remove-label`。
- 工程实施通过合并 Pull Request 结单。PR 面向仓库默认分支，正文为对应规格和每张工单分别写明 `Closes #<编号>`。实施期间保持这些 Issue 开放，由 GitHub 在 PR 合并后自动关闭。
- 无需代码交付的 Issue 可先评论说明结果，再用 `gh issue close <n>` 手动关闭。已关闭的工单如需补充说明，单独发表评论。

## Pull requests as a triage surface

**PRs as a request surface: no.**

外部 PR 默认不进入 triage 队列。遇到类型不明的编号，先用 `gh pr view <n>` 判断，再查 Issue。

## Wayfinding operations

- `/wayfinder` 用带 `wayfinder:map` 标签的工单保存 Notes、Decisions so far 和 Fog。
- 每个问题建一个子工单，标签为 `wayfinder:<type>`，类型为 research、prototype、grilling 或 task。无法使用子工单时，在主工单中维护任务列表，并在子工单中标明归属。
- 按主工单中的顺序，选择第一个开放、无阻塞且无人认领的子工单。开始工作前先用 `gh issue edit <n> --add-assignee @me` 认领。
- 完成后评论回答并关闭子工单，在主工单的 `## Decisions so far` 下补充结论摘要和链接。
