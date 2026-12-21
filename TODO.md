# TokenBar 开发任务清单

按 T 编号从上往下看，点击任务查看验收条件。勾选表示 GitHub Issue 已关闭。
未标注的任务为 `enhancement` · `ready-for-agent`；其他任务单独标明[类型和分诊状态](docs/agents/triage-labels.md)。

## 开发任务

- [ ] [T01 建立启动、刷新与统计性能基线](https://github.com/XiaoXie0627/TokenBar/issues/19) · #19
- [ ] [T02 让旧 JS 与新增 TS 全部通过严格类型检查](https://github.com/XiaoXie0627/TokenBar/issues/20) · #20
- [ ] [T03 用 Rust 序列化样本验证前端 IPC 契约](https://github.com/XiaoXie0627/TokenBar/issues/21) · #21
- [ ] [T04 用 Vite 构建主窗口、Hover 和 Toast](https://github.com/XiaoXie0627/TokenBar/issues/22) · #22
- [ ] [T05 让静态检查和端到端测试覆盖模块化前端](https://github.com/XiaoXie0627/TokenBar/issues/23) · #23
- [ ] [T06 统一开发命令并比对静态产物](https://github.com/XiaoXie0627/TokenBar/issues/24) · #24
- [ ] [T07 切换前端目录、三窗口入口和发布流程](https://github.com/XiaoXie0627/TokenBar/issues/25) · #25 · `enhancement` · `ready-for-human`
- [ ] [T08 按业务管理 IPC 和窗口状态](https://github.com/XiaoXie0627/TokenBar/issues/26) · #26
- [ ] [T09 统一提供方能力与登录状态](https://github.com/XiaoXie0627/TokenBar/issues/27) · #27
- [ ] [T10 隔离退出或换号后的旧额度](https://github.com/XiaoXie0627/TokenBar/issues/28) · #28 · `bug` · `ready-for-agent`
- [ ] [T11 统一托盘、预览和主窗口的额度显示](https://github.com/XiaoXie0627/TokenBar/issues/29) · #29 · `bug` · `ready-for-agent`
- [ ] [T12 实机验证托盘、悬浮预览和无托盘入口](https://github.com/XiaoXie0627/TokenBar/issues/30) · #30 · `enhancement` · `ready-for-human`
- [ ] [T13 分开配置 5H 和每周低额度提醒](https://github.com/XiaoXie0627/TokenBar/issues/31) · #31
- [ ] [T14 跨重启去重，区分提醒判定与实际投递](https://github.com/XiaoXie0627/TokenBar/issues/32) · #32
- [ ] [T15 接入系统通知与桌面浮窗回退](https://github.com/XiaoXie0627/TokenBar/issues/33) · #33 · `enhancement` · `ready-for-human`
- [ ] [T16 5H 额度恢复后只通知一次](https://github.com/XiaoXie0627/TokenBar/issues/34) · #34
- [ ] [T17 将 5H 到期检查纳入刷新调度](https://github.com/XiaoXie0627/TokenBar/issues/35) · #35 · `enhancement` · `ready-for-human`
- [ ] [T18 确保生成年度报告不写入数据](https://github.com/XiaoXie0627/TokenBar/issues/36) · #36 · `bug` · `ready-for-agent`
- [ ] [T19 分开年度报告的数据更新与只读生成](https://github.com/XiaoXie0627/TokenBar/issues/37) · #37
- [ ] [T20 来源读取失败时阻止报告导出](https://github.com/XiaoXie0627/TokenBar/issues/38) · #38
- [ ] [T21 完善年度用量、效率与成本分析](https://github.com/XiaoXie0627/TokenBar/issues/39) · #39
- [ ] [T22 迁移年度报告视频预览与保存](https://github.com/XiaoXie0627/TokenBar/issues/40) · #40
- [ ] [T23 支持年度报告图片与结构化数据导出](https://github.com/XiaoXie0627/TokenBar/issues/41) · #41
- [ ] [T24 迁移用量概览和模型明细](https://github.com/XiaoXie0627/TokenBar/issues/42) · #42
- [ ] [T25 迁移请求详情和留存提示](https://github.com/XiaoXie0627/TokenBar/issues/43) · #43
- [ ] [T26 迁移分享卡片和热力图](https://github.com/XiaoXie0627/TokenBar/issues/44) · #44
- [ ] [T27 迁移通用设置、主题和语言切换](https://github.com/XiaoXie0627/TokenBar/issues/45) · #45
- [ ] [T28 整理主窗口导航、仪表盘和窗口生命周期](https://github.com/XiaoXie0627/TokenBar/issues/46) · #46
- [ ] [T29 迁移版本提示与更新交互](https://github.com/XiaoXie0627/TokenBar/issues/47) · #47
- [ ] [T30 明确并改版首个 UI 操作流程](https://github.com/XiaoXie0627/TokenBar/issues/48) · #48 · `enhancement` · `needs-info`
- [ ] [T31 复测并优化路径探测与状态广播](https://github.com/XiaoXie0627/TokenBar/issues/49) · #49
- [ ] [T32 复测增量索引和年度报告性能](https://github.com/XiaoXie0627/TokenBar/issues/50) · #50
- [ ] [T33 联合验收 TypeScript 迁移、桌面行为与交付产物](https://github.com/XiaoXie0627/TokenBar/issues/51) · #51 · `enhancement` · `ready-for-human`

## 需求说明与未排期事项

以下记录不重复排入开发队列。新需求确定范围后使用下一个 T 编号，不改动已有编号。

- [ ] [架构升级：目标与开发顺序](https://github.com/XiaoXie0627/TokenBar/issues/18) · #18 · `enhancement` · `ready-for-human`
- [ ] [UI 重构](https://github.com/XiaoXie0627/TokenBar/issues/11) · #11 · `enhancement` · `needs-info`
- [ ] [5H 额度到期检查与恢复通知](https://github.com/XiaoXie0627/TokenBar/issues/12) · #12 · `enhancement` · `ready-for-human`
- [ ] [年度报告重构](https://github.com/XiaoXie0627/TokenBar/issues/13) · #13 · `enhancement` · `ready-for-human`
- [ ] [状态栏修复](https://github.com/XiaoXie0627/TokenBar/issues/14) · #14 · `bug` · `needs-info`
- [ ] [其他细节修复](https://github.com/XiaoXie0627/TokenBar/issues/15) · #15 · `bug` · `needs-info`
- [ ] [[Q25] 后续评估 Rust 到 TypeScript 类型自动生成（暂缓）](https://github.com/XiaoXie0627/TokenBar/issues/52) · #52 · `enhancement` · `needs-triage`

[GitHub Issues](https://github.com/XiaoXie0627/TokenBar/issues) · [开发计划](docs/architecture/plan.md) · [验收清单](docs/architecture/checks.md)
