<div align="center">

# 🖥️ TokenMonitor

**DeepSeek 余额追踪专属工具**

[![GitHub Release](https://img.shields.io/github/v/release/10086Cai/token-monitor?style=flat-square&color=blue)](https://github.com/10086Cai/token-monitor/releases)
[![GitHub Downloads](https://img.shields.io/github/downloads/10086Cai/token-monitor/total?style=flat-square&color=green)](https://github.com/10086Cai/token-monitor/releases)
[![GitHub Stars](https://img.shields.io/github/stars/10086Cai/token-monitor?style=flat-square&color=yellow)](https://github.com/10086Cai/token-monitor)
[![GitHub Issues](https://img.shields.io/github/issues/10086Cai/token-monitor?style=flat-square&color=orange)](https://github.com/10086Cai/token-monitor/issues)
[![License](https://img.shields.io/github/license/10086Cai/token-monitor?style=flat-square&color=purple)](https://github.com/10086Cai/token-monitor/blob/main/LICENSE)

[📥 下载最新版本](https://github.com/10086Cai/token-monitor/releases/download/v1.0.0/TokenMonitor.zip) · [📖 文档](#快速开始) · [🐛 报告问题](https://github.com/10086Cai/token-monitor/issues)

</div>

---

## 📋 项目简介

TokenMonitor 是一款专为 DeepSeek 用户设计的桌面应用程序，帮助你轻松追踪和管理 AI API 的使用情况与余额。采用现代化技术栈构建，提供流畅的用户体验和可靠的数据追踪能力。

### 🎯 为什么选择 TokenMonitor？

- **实时监控** - 实时追踪 DeepSeek API 的余额变化和使用情况
- **多账户支持** - 同时管理多个 DeepSeek 账户，一目了然
- **数据可视化** - 直观的图表展示使用趋势和消费明细
- **本地优先** - 所有数据存储在本地，保护你的隐私安全
- **轻量高效** - 基于 Tauri 构建，体积小、启动快、资源占用低

---

## ✨ 核心功能

| 功能 | 描述 |
|------|------|
| 💰 **余额追踪** | 实时显示账户余额、已用额度和剩余配额 |
| 📊 **使用统计** | 按时间维度统计 API 调用次数和 Token 消耗 |
| 👥 **多账户管理** | 支持添加和切换多个 DeepSeek 账户 |
| 🔄 **自动同步** | 定期自动获取最新余额和使用数据 |
| 📈 **趋势分析** | 可视化展示历史使用趋势和消费变化 |
| 🔔 **余额提醒** | 余额低于阈值时自动提醒 |
| 🌙 **深色主题** | 护眼的深色界面设计 |
| 🔒 **隐私保护** | 数据完全本地存储，不上传任何服务器 |

---

## 🛠️ 技术架构

```
┌─────────────────────────────────────────────────────────┐
│                     TokenMonitor                        │
├─────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐    │
│  │   Vue 3     │  │  TypeScript │  │ Tailwind    │    │
│  │   Frontend  │  │   Type      │  │    CSS      │    │
│  └─────────────┘  └─────────────┘  └─────────────┘    │
│                        │                                │
│              ┌─────────┴─────────┐                     │
│              │    Tauri 2 IPC    │                     │
│              └─────────┬─────────┘                     │
│                        │                                │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐    │
│  │    Rust     │  │   DeepSeek  │  │   JSON      │    │
│  │   Backend   │  │   API       │  │   Storage   │    │
│  └─────────────┘  └─────────────┘  └─────────────┘    │
└─────────────────────────────────────────────────────────┘
```

### 技术栈详情

| 层级 | 技术 | 说明 |
|------|------|------|
| **前端框架** | Vue 3 | 组合式 API，响应式界面 |
| **类型系统** | TypeScript | 类型安全，代码质量保障 |
| **UI 样式** | Tailwind CSS | 原子化 CSS，快速开发 |
| **桌面框架** | Tauri 2 | 轻量级跨平台桌面应用 |
| **后端语言** | Rust | 高性能、内存安全 |
| **构建工具** | Vite | 极速的开发体验 |
| **数据存储** | JSON | 本地文件存储，简单可靠 |

---

## 🚀 快速开始

### 方式一：直接下载（推荐）

1. **下载应用**
   - 前往 [Releases 页面](https://github.com/10086Cai/token-monitor/releases/latest)
   - 下载 `TokenMonitor.zip`

2. **安装运行**
   ```bash
   # 解压到任意目录
   # 双击运行 TokenMonitor.exe
   ```

3. **配置账户**
   - 打开应用设置
   - 输入你的 DeepSeek 平台 API Token
   - 保存配置

### 方式二：从源码构建

**环境要求：**
- Node.js >= 18
- Rust >= 1.70
- pnpm (推荐)

```bash
# 1. 克隆仓库
git clone https://github.com/10086Cai/token-monitor.git
cd token-monitor

# 2. 安装前端依赖
npm install

# 3. 开发模式运行
npm run dev

# 4. 构建生产版本
npm run build
```

---

## 📁 项目结构

```
token-monitor/
├── src/                        # 前端源码
│   ├── components/             # Vue 组件
│   │   ├── Dashboard.vue       # 主仪表板
│   │   ├── AccountDetail.vue   # 账户详情
│   │   ├── CostDetail.vue      # 费用明细
│   │   └── Settings.vue        # 设置页面
│   ├── composables/            # 组合式函数
│   ├── router/                 # 路由配置
│   ├── App.vue                 # 根组件
│   └── main.ts                 # 入口文件
├── src-tauri/                  # Tauri 后端
│   ├── src/
│   │   ├── commands/           # Tauri 命令
│   │   ├── services/           # 服务层
│   │   │   ├── deepseek.rs     # DeepSeek API
│   │   │   └── deepseek_platform.rs
│   │   └── lib.rs              # 库入口
│   └── Cargo.toml              # Rust 配置
├── public/                     # 静态资源
├── index.html                  # HTML 入口
├── package.json                # 项目配置
└── vite.config.ts              # Vite 配置
```

---

## ⚙️ 配置说明

### API Token 配置

1. 登录 [DeepSeek 平台](https://platform.deepseek.com)
2. 进入 API Keys 页面
3. 创建或复制你的 API Token
4. 在 TokenMonitor 设置中粘贴 Token

### 数据存储位置

应用数据存储在系统默认的应用数据目录：

| 系统 | 路径 |
|------|------|
| Windows | `%APPDATA%/token-monitor/` |
| macOS | `~/Library/Application Support/token-monitor/` |
| Linux | `~/.config/token-monitor/` |

---

## 🤝 贡献指南

欢迎贡献代码！请遵循以下步骤：

1. **Fork 仓库**
2. **创建特性分支**
   ```bash
   git checkout -b feature/amazing-feature
   ```
3. **提交更改**
   ```bash
   git commit -m 'Add amazing feature'
   ```
4. **推送到分支**
   ```bash
   git push origin feature/amazing-feature
   ```
5. **创建 Pull Request**

### 开发规范

- 使用 TypeScript 严格模式
- 遵循 Vue 3 组合式 API 风格
- 提交信息遵循 [Conventional Commits](https://www.conventionalcommits.org)
- 代码格式化使用 Prettier
- 代码检查使用 ESLint

---

## 🐛 问题反馈

遇到问题？请通过以下方式反馈：

1. **查看现有 Issue** - 可能已有解决方案
2. **创建新 Issue** - 详细描述问题和复现步骤
3. **加入讨论** - 在 Discussions 中交流

[提交 Issue](https://github.com/10086Cai/token-monitor/issues/new)

---

## 📄 更新日志

### v1.0.0 (2026-05-14)
- 🎉 首次发布
- ✨ 支持 DeepSeek 余额追踪
- ✨ 多账户管理功能
- ✨ 实时数据同步
- ✨ 深色主题界面

查看完整更新日志：[Releases](https://github.com/10086Cai/token-monitor/releases)

---

## 📜 许可证

本项目采用 [MIT 许可证](LICENSE) 开源。

```
MIT License

Copyright (c) 2026 10086Cai

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

---

<div align="center">

**⭐ 如果这个项目对你有帮助，请给个 Star 支持一下！**

Made with ❤️ by [10086Cai](https://github.com/10086Cai)

</div>