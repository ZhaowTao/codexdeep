# 更新日志

## 1.4.0 - 2026-08-08

Codexdeep 独立版本发布，基于 Codex++（BigPizzaV3/CodexPlusPlus）修改。

### 新功能

- DeepSeek 官方 Codex 接入：三步向导（选模型 → 填 Key → 预览应用）。
- 官方模型元数据模板：推理档位、工具格式，opt-in 开启后生效（`deepseekOfficialMetadata`）。
- 模型列表支持 `[1M]` 上下文窗口后缀，自动生成 Codex 原生 `model_catalog_json`，后缀只进 catalog、不进请求。
- 兼容 DeepSeek 官方接入脚本预检：开启官方元数据的 profile 附带同字段 deepseek 镜像段，官方脚本可走快速路径。

### 修复

- VLM bridge 支持工具（tool）消息中的图片，分析结果注入对应消息。
- 协议代理跳过无 content 的元数据条目（如 `additional_tools`），不再转发空消息。
- 修复从 Stepwise 浮窗打开 Manager 被瞬闪关闭的问题（新增 `/manager/open-transient`）。
- 安装包下载流程加固：连接 15s 超时、下载 600s 超时、错误分阶段分类并写入诊断日志。
- 适配当前 Codex 主界面，恢复注入兼容性。
- 官方 App 支持原生新对话流程后，删除自研 projectless 主窗口注入逻辑（-936 行）与无用注入适配器。
- Tauri 开发环境 devUrl 对齐 `127.0.0.1`。

### 品牌与发布

- 项目更名为 Codexdeep，更新仓库地址、应用名、安装包名与 bundle id。
- 移除上游赞助商、广告源与收款渠道。
- 更新检查指向 Codexdeep 自己的 GitHub Releases。
- 更换应用图标。
