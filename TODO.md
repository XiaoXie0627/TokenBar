# TokenBar 待办

以 [GitHub Issues](https://github.com/XiaoXie0627/TokenBar/issues) 为准。此处是[手动同步的任务索引](docs/agents/issue-tracker.md#sync-todomd)，勾选表示 Issue 已关闭。[分诊状态说明](docs/agents/triage-labels.md)

## 专项与产品父单

- [ ] [#18 架构现代化专项：按业务迁移 TypeScript，统一 Rust 业务规则与多窗口行为](https://github.com/XiaoXie0627/TokenBar/issues/18) · `enhancement` · `ready-for-human`
- [ ] [#11 UI 重构](https://github.com/XiaoXie0627/TokenBar/issues/11) · `enhancement` · `needs-info`
- [ ] [#12 5H 额度到期检查与恢复通知](https://github.com/XiaoXie0627/TokenBar/issues/12) · `enhancement` · `ready-for-human`
- [ ] [#13 年度报告重构](https://github.com/XiaoXie0627/TokenBar/issues/13) · `enhancement` · `ready-for-human`

## 工程基础与类型契约

- [ ] [#20 [F01] 对全部旧 JS 和新增 TS 启用严格类型检查](https://github.com/XiaoXie0627/TokenBar/issues/20) · `enhancement` · `ready-for-agent`
- [ ] [#21 [F02] 用 Rust 序列化样本验证前端 IPC 读取](https://github.com/XiaoXie0627/TokenBar/issues/21) · `enhancement` · `ready-for-agent`
- [ ] [#22 [F03] 试建 Vite 主窗口、Hover 和 Toast 三个入口](https://github.com/XiaoXie0627/TokenBar/issues/22) · `enhancement` · `ready-for-agent`
- [ ] [#23 [F04] 让静态检查和 Playwright 覆盖模块化前端](https://github.com/XiaoXie0627/TokenBar/issues/23) · `enhancement` · `ready-for-agent`
- [ ] [#24 [F05] 统一跨平台工程命令并实现无副作用的产物比对](https://github.com/XiaoXie0627/TokenBar/issues/24) · `enhancement` · `ready-for-agent`
- [ ] [#25 [F06] 切换三窗口源码、静态交付目录和发布入口](https://github.com/XiaoXie0627/TokenBar/issues/25) · `enhancement` · `ready-for-human`
- [ ] [#26 [F07] 按业务组织 IPC 与各窗口独立的 Zustand 状态](https://github.com/XiaoXie0627/TokenBar/issues/26) · `enhancement` · `ready-for-agent`

## 提供方与托盘

- [ ] [#27 [P01] 统一提供方能力、登录引导与读数状态](https://github.com/XiaoXie0627/TokenBar/issues/27) · `enhancement` · `ready-for-agent`
- [ ] [#28 [P02] 隔离退出或换号后失效的历史额度](https://github.com/XiaoXie0627/TokenBar/issues/28) · `bug` · `ready-for-agent`
- [ ] [#29 [T01] 让原生托盘、设置预览与 Hover 共用额度展示计划](https://github.com/XiaoXie0627/TokenBar/issues/29) · `bug` · `ready-for-agent`
- [ ] [#30 [T02] 实机验收托盘菜单、Hover 与无托盘入口](https://github.com/XiaoXie0627/TokenBar/issues/30) · `enhancement` · `ready-for-human`

## 额度提醒与恢复

- [ ] [#31 [N01] 分开配置 5H 与每周低额度提醒](https://github.com/XiaoXie0627/TokenBar/issues/31) · `enhancement` · `ready-for-agent`
- [ ] [#32 [N02] 持久化低额度档位并区分判定与实际投递](https://github.com/XiaoXie0627/TokenBar/issues/32) · `enhancement` · `ready-for-agent`
- [ ] [#33 [N03] 为后台提醒增加系统通知与单渠道回退](https://github.com/XiaoXie0627/TokenBar/issues/33) · `enhancement` · `ready-for-human`
- [ ] [#34 [N04] 在 5H 额度脱离低额度区间后通知一次](https://github.com/XiaoXie0627/TokenBar/issues/34) · `enhancement` · `ready-for-agent`
- [ ] [#35 [N05] 将 5H 到期检查接入现有刷新调度](https://github.com/XiaoXie0627/TokenBar/issues/35) · `enhancement` · `ready-for-human`

## Replay 年度报告

- [ ] [#36 [R01] 让 Replay 生成完全只读，不隐式推进采集](https://github.com/XiaoXie0627/TokenBar/issues/36) · `bug` · `ready-for-agent`
- [ ] [#37 [R02] 拆分 Replay 的显式数据更新与只读生成](https://github.com/XiaoXie0627/TokenBar/issues/37) · `enhancement` · `ready-for-agent`
- [ ] [#38 [R03] 阻止导出读取失败的年度报告](https://github.com/XiaoXie0627/TokenBar/issues/38) · `enhancement` · `ready-for-agent`
- [ ] [#39 [R04] 补齐可复算的年度用量、效率与成本分析](https://github.com/XiaoXie0627/TokenBar/issues/39) · `enhancement` · `ready-for-agent`
- [ ] [#40 [R05] 迁移 Replay 视频预览、编码与分块保存](https://github.com/XiaoXie0627/TokenBar/issues/40) · `enhancement` · `ready-for-agent`
- [ ] [#41 [R06] 增加年度报告图片与结构化数据导出](https://github.com/XiaoXie0627/TokenBar/issues/41) · `enhancement` · `ready-for-agent`

## 用量、设置与界面

- [ ] [#42 [U01] 迁移用量概览与模型明细，复用增量索引](https://github.com/XiaoXie0627/TokenBar/issues/42) · `enhancement` · `ready-for-agent`
- [ ] [#43 [U02] 迁移请求详情与历史留存提示](https://github.com/XiaoXie0627/TokenBar/issues/43) · `enhancement` · `ready-for-agent`
- [ ] [#44 [U03] 迁移分享卡片与热力图并统一用量口径](https://github.com/XiaoXie0627/TokenBar/issues/44) · `enhancement` · `ready-for-agent`
- [ ] [#45 [S01] 迁移通用设置、主题与双语切换](https://github.com/XiaoXie0627/TokenBar/issues/45) · `enhancement` · `ready-for-agent`
- [ ] [#46 [S02] 收敛主窗口导航、仪表盘和生命周期](https://github.com/XiaoXie0627/TokenBar/issues/46) · `enhancement` · `ready-for-agent`
- [ ] [#47 [S03] 迁移版本与更新交互，保留独立验签路径](https://github.com/XiaoXie0627/TokenBar/issues/47) · `enhancement` · `ready-for-agent`
- [ ] [#48 [V01] 明确首个 UI 改版流程并按对照稿验收](https://github.com/XiaoXie0627/TokenBar/issues/48) · `enhancement` · `needs-info`

## 性能与联合验收

- [ ] [#19 [M01] 建立冷启动、刷新、索引与 Replay 的性能基线](https://github.com/XiaoXie0627/TokenBar/issues/19) · `enhancement` · `ready-for-agent`
- [ ] [#49 [M02] 复测并按证据减少重复路径探测和广播](https://github.com/XiaoXie0627/TokenBar/issues/49) · `enhancement` · `ready-for-agent`
- [ ] [#50 [M03] 复测增量索引和年度报告的资源开销](https://github.com/XiaoXie0627/TokenBar/issues/50) · `enhancement` · `ready-for-agent`
- [ ] [#51 [G01] 验收全量 TypeScript 迁移、平台行为与交付产物](https://github.com/XiaoXie0627/TokenBar/issues/51) · `enhancement` · `ready-for-human`

## 独立待办（暂缓）

- [ ] [#52 [Q25] 后续评估 Rust 到 TypeScript 类型自动生成（暂缓）](https://github.com/XiaoXie0627/TokenBar/issues/52) · `enhancement` · `needs-triage`

## 待定位缺陷

- [ ] [#14 状态栏修复](https://github.com/XiaoXie0627/TokenBar/issues/14) · `bug` · `needs-info`
- [ ] [#15 其他细节修复](https://github.com/XiaoXie0627/TokenBar/issues/15) · `bug` · `needs-info`
