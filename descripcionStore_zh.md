# Ficha de Microsoft Store — 中文（简体） / Chinese (Simplified, zh-CN)

> Partner Center 的每个字段都放在单独的代码块中（语言 **Chinese (Simplified) / 中文(中国)**）：在 DBV MD Reader 中点击代码块的 **复制** 按钮，再粘贴到对应的输入框。功能和搜索词每个一块，因为表单中每一项都是单独的输入框。括号中是字符数和表单上限。**认证说明**不在这里：每次提交只有一个字段，使用 [`descripcionStore_en.md`](./descripcionStore_en.md) 中的内容。此翻译由 AI 完成，建议由母语人士审阅。

---

## 描述 / Description *

(2026 / 10000)

```text
DBV Unreal AI 是一款面向 Unreal Engine 5.9、5.8.4 以及 UEFN（Verse）的原生 AI 助手：轻量、快速、默认在本地运行，并尊重你的隐私——没有强制订阅、没有广告，也没有侵入性的遥测。

它通过 Unreal 编辑器自带的 Model Context Protocol（MCP）HTTP 服务器，直接连接正在运行的编辑器。你可以用自然语言创建、修改和分析 3D 场景，用 AI 生成世界和物体，并以可撤销、安全的方式执行自动化脚本。

与引擎相关的整个工作流程都在本地完成。AI 助手灵活且可选：你可以使用 Ollama 或 LM Studio 运行本地模型（数据不离开你的电脑），通过命令行智能体使用你已有的订阅（Claude Code、Google Antigravity、GitHub Copilot、Codex、Gemini、Cursor、OpenCode），或使用云端 API 密钥（Anthropic、OpenAI、Google AI Studio、OpenRouter），并完全掌控费用。

主要功能：
• 通过 MCP HTTP（端口 8000）与 Unreal Engine 5.9 和 5.8.4 原生双向通信
• UEFN 与 Verse：AI 依据你所用版本的真实 API 编写 Verse，应用用 BuildAll 编译，每个错误都返回给 AI 直到编译通过；可在 UEFN 会话中测试，提供 Scene Graph 配方，并可用 UEFNKit 制作测试副本
• 发布 UEFN 岛屿：提交前检查、按 actor 查看内存、使用 Spatial Profiler 的引导性能测试，并借助 AI 准备 Creator Portal 页面和图片
• 在 Unreal Engine 5.9 中使用 Epic 的 Kimodo 从文本生成动画：AI 生成动画、烘焙根运动并保存到资源库；之后可导入 5.8.4 或 5.9，并转到其他角色（包括 MetaHuman）
• Unreal Engine 5.8.4 和 5.9 中的 Fab 内容：安装前可查看每个产品的缩略图和链接；只安装免费或已拥有且与你的编辑器兼容的内容，包括 Quixel Megascans
• 黑匣子：在不修改项目的情况下记录游戏，用按键标记时刻，并用数据分析，以调试只在游玩时出现的问题
• 在应用中用确定性工具为 MetaHuman 穿衣：贴合身体的布料连衣裙（Chaos Cloth）、保留材质的贴身衬衫和裤子，以及可保存到资源库以便重复使用的服装
• 使用本地微服务、ElevenLabs 和 Freesound 生成音效，并直接导入 Unreal
• 三种 AI 助手模式：本地（离线）、订阅（命令行智能体）和云端 API
• 内置支持 Google Antigravity CLI、Claude Code、GitHub Copilot、Codex、Gemini CLI、Cursor 和 OpenCode
• 自主级别，以及 AI 等待你批准时的提醒
• 使用 World Labs Marble 生成并放置照片级真实感世界（Gaussian Splatting .spz 与 .glb 碰撞网格）
• 使用 Tripo3D v3 生成 3D 模型、自动绑定骨骼并制作动画
• 自研 C++ Gaussian Splatting，由 GPU 绘制并支持随视角变化的颜色：无需商业插件即可显示 1000 万个 splat 的场景（在 5.9 中也可使用 Epic 的 GaussianSplat 插件）
• AI 可修改项目的 C++ 代码（始终以供你审阅的更改形式提出），应用会用 Live Coding 或 Unreal Build Tool 进行编译
• 分步引导的配方，并在编辑器中做最终检查；可离线搜索 Unreal 指南
• Convai 对话角色，以及关卡中带名称的区域
• 基于 Three.js 的交互式 3D 预览与影棚级布光
• 自动准备 Unreal Engine 项目，并保留可还原的备份
• 实时检查并截取视口，帮助 AI 理解场景
• 可将图片和文档粘贴（Ctrl+V）或拖入对话，并显示缩略图，AI 能看到它们并配合 Tripo 使用
• 在 Unreal Engine 中一键安全撤销整轮操作
• 独立、可版本化的项目记忆与计划，保存在磁盘上
• 自动检测多个同时运行的 Unreal Engine 实例和项目
• 交互式帮助中心（F1）：Unreal Engine 指南、快捷键以及连接每种 AI 的完整指南，可离线使用
• 界面支持简体中文、英语和西班牙语，提供十种主题（含高对比度）以及自定义主题
• 完全私密：你的项目和关卡不会离开你的电脑
• MIT 开源许可证
```

---

## 此版本的新增功能 / What's new in this version

(400 / 1500)

```text
v0.10.0：借助 AI 准备发布你的 UEFN 岛屿
• 准备发布：在 UEFN 中打开岛屿后，应用会检查 Verse、实验性 API、内存、大小、资产和未保存的更改，并说明哪些问题会阻止发布以及如何修复。只读取，不修改。
• 性能：使用 Spatial Profiler 的引导测试会显示 UEFN 隐藏的卡顿及其在地图上的位置，结束后恢复分析器原状。
• 岛屿页面与图片：AI 用西班牙语和英语撰写标题、描述和标签，应用会把你的截图裁剪为 Creator Portal 要求的准确尺寸，不拉伸。
• 适配 UEFN 44.10：「给我看看」会在 UEFN 中定位占用内存最多的 actor。
• AI 工作时也能给它发消息，并随时看到它在做什么。
• 版本控制：Lore、Git 或 Perforce，可在应用中保存版本并修复 Lore。
• PDF 用户手册（西班牙语），从安装到发布岛屿。
```

---

## 产品功能 / Product features (hasta 20)

**1.** (42 / 200)

```text
通过 MCP HTTP 原生连接 Unreal Engine 5.9 和 5.8.4
```

**2.** (24 / 200)

```text
AI 助手支持本地、订阅和云端 API 三种方式
```

**3.** (52 / 200)

```text
兼容 Claude Code、Antigravity、Copilot、Cursor 和 OpenCode
```

**4.** (34 / 200)

```text
使用 Gaussian Splats (.spz) 生成 3D 世界
```

**5.** (20 / 200)

```text
使用 Tripo3D 生成角色并制作动画
```

**6.** (32 / 200)

```text
自研 GPU Gaussian Splatting，无需商业插件
```

**7.** (16 / 200)

```text
带影棚布光的交互式 3D 查看器
```

**8.** (19 / 200)

```text
自动且可还原地准备 Unreal 项目
```

**9.** (12 / 200)

```text
截取视口以理解场景上下文
```

**10.** (12 / 200)

```text
在界面中一键撤销整轮操作
```

**11.** (16 / 200)

```text
保存在磁盘上、可版本化的项目记忆
```

**12.** (18 / 200)

```text
支持多个 Unreal 实例同时运行
```

**13.** (37 / 200)

```text
在 Unreal Engine 5.9 中用 Kimodo 从文本生成动画
```

**14.** (35 / 200)

```text
UEFN 与 Verse：AI 编写、编译并测试你的 Verse 代码
```

**15.** (24 / 200)

```text
带缩略图和链接的 Fab 内容，仅限免费或已拥有
```

**16.** (16 / 200)

```text
界面支持简体中文、英语和西班牙语
```

**17.** (14 / 200)

```text
可将图片和文档粘贴或拖入对话
```

**18.** (12 / 200)

```text
基于 MIT 许可证开源
```

**19.** (18 / 200)

```text
AI 修改并编译项目的 C++ 代码
```

**20.** (17 / 200)

```text
引导配方与离线 Unreal 指南
```

---

## 搜索词 / Search terms (hasta 7)

**1.** (13 / 40)

```text
Unreal Engine
```

**2.** (4 / 40)

```text
虚幻引擎
```

**3.** (5 / 40)

```text
AI 助手
```

**4.** (9 / 40)

```text
3D 生成式 AI
```

**5.** (22 / 40)

```text
Model Context Protocol
```

**6.** (18 / 40)

```text
Gaussian Splatting
```

**7.** (10 / 40)

```text
UEFN Verse
```

---

## 简短描述 / Short description (hasta 270 caracteres) *

(114 / 270)

```text
面向 Unreal Engine 5.9、5.8.4 和 UEFN（Verse）的原生 AI 助手。通过 MCP HTTP 连接编辑器，协助创建和修改 3D 场景，生成世界、角色以及基于文本的动画，默认在本地运行并尊重你的隐私。
```
