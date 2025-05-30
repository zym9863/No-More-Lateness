# 不再来迟 | [English](README_EN.md)

# 不再来迟 - 智能时间管理应用

一个基于Tauri和Vue 3构建的桌面时间管理应用，帮助用户培养良好的守时习惯。

## 功能特性

### 🎯 核心功能
- **智能事件管理**：创建、编辑、删除事件，支持多种事件类型
- **时间规划**：自动计算准备时间和出发时间
- **智能提醒**：多级提醒系统，包括准备提醒和出发提醒
- **迟到记录**：记录和分析迟到情况，识别迟到模式
- **习惯分析**：生成个性化的时间管理分析报告

### 📊 数据分析
- 准时率统计
- 平均延误时间分析
- 迟到原因分布
- 时间趋势可视化
- 个性化改进建议

### ⚙️ 个性化设置
- 通知偏好设置
- 默认时间配置
- 主题切换（浅色/深色/自动）
- 数据导出和管理

## 技术栈

### 前端
- **Vue 3** - 现代化前端框架
- **TypeScript** - 类型安全
- **Vue Router** - 路由管理
- **CSS3** - 响应式设计

### 后端
- **Rust** - 高性能系统编程语言
- **Tauri** - 现代桌面应用框架
- **Serde** - 序列化/反序列化
- **Chrono** - 日期时间处理

### 特性
- **跨平台**：支持Windows、macOS、Linux
- **原生性能**：Rust后端确保高性能
- **小体积**：相比Electron应用更小的打包体积
- **安全性**：Tauri提供的安全架构

## 项目结构

```
no-more-lateness/
├── src/                    # Vue前端源码
│   ├── views/             # 页面组件
│   │   ├── Dashboard.vue  # 仪表盘
│   │   ├── AddEvent.vue   # 添加事件
│   │   ├── EventList.vue  # 事件列表
│   │   ├── Analytics.vue  # 习惯分析
│   │   └── Settings.vue   # 设置页面
│   ├── services/          # 服务层
│   ├── types/             # 类型定义
│   ├── router/            # 路由配置
│   └── App.vue           # 主应用组件
├── src-tauri/             # Tauri后端
│   ├── src/
│   │   ├── main.rs       # 主程序入口
│   │   └── lib.rs        # 数据结构定义
│   ├── Cargo.toml        # Rust依赖配置
│   └── tauri.conf.json   # Tauri配置
├── package.json           # 前端依赖配置
└── README.md             # 项目说明
```

## 开发环境设置

### 前置要求
- Node.js 16+
- Rust 1.70+
- Tauri CLI

### 安装依赖

1. 安装前端依赖：
```bash
npm install
```

2. 安装Tauri CLI：
```bash
npm install -g @tauri-apps/cli
```

### 开发模式运行

```bash
npm run tauri dev
```

### 构建应用

```bash
npm run tauri build
```

## 主要组件说明

### 1. 事件管理 (EventService)
- 创建、更新、删除事件
- 事件状态管理
- 时间计算和验证

### 2. 提醒系统 (ReminderManager)
- 智能提醒调度
- 多级提醒设置
- 桌面通知集成

### 3. 数据分析 (Analytics)
- 习惯模式识别
- 统计数据计算
- 可视化图表生成

### 4. 时间工具 (TimeUtils)
- 时间格式化
- 相对时间计算
- 时区处理

## 数据模型

### Event（事件）
```rust
pub struct Event {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub event_type: EventType,
    pub start_time: DateTime<Local>,
    pub location: Option<String>,
    pub preparation_time: i32,
    pub travel_time: i32,
    pub transport_mode: TransportMode,
    pub is_recurring: bool,
    pub reminder_times: Vec<i32>,
    pub created_at: DateTime<Local>,
    pub updated_at: DateTime<Local>,
}
```

### LatenessRecord（迟到记录）
```rust
pub struct LatenessRecord {
    pub id: String,
    pub event_id: String,
    pub event_title: String,
    pub scheduled_time: DateTime<Local>,
    pub actual_arrival_time: Option<DateTime<Local>>,
    pub delay_minutes: i32,
    pub reason: LatenessReason,
    pub notes: Option<String>,
    pub recorded_at: DateTime<Local>,
}
```

## 使用指南

### 1. 创建事件
1. 点击"添加事件"按钮
2. 填写事件信息（标题、时间、地点等）
3. 设置准备时间和出行时间
4. 配置提醒设置
5. 保存事件

### 2. 记录状态
1. 在事件发生后，点击"记录状态"
2. 选择到达状态（准时/迟到/提前）
3. 如果迟到，记录迟到时间和原因
4. 添加备注（可选）

### 3. 查看分析
1. 进入"习惯分析"页面
2. 选择分析时间段
3. 查看准时率、平均延误等统计
4. 阅读个性化改进建议

### 4. 个性化设置
1. 进入"设置"页面
2. 配置通知偏好
3. 设置默认时间参数
4. 选择界面主题

## 贡献指南

1. Fork项目
2. 创建功能分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 打开Pull Request

## 许可证

本项目采用MIT许可证 - 查看 [LICENSE](LICENSE) 文件了解详情

## 版本历史

- **v1.0.0** - 初始版本
  - 基础事件管理功能
  - 智能提醒系统
  - 习惯分析功能
  - 个性化设置

## 致谢

感谢以下开源项目的支持：
- [Tauri](https://tauri.app/) - 现代桌面应用框架
- [Vue.js](https://vuejs.org/) - 渐进式JavaScript框架
- [Rust](https://www.rust-lang.org/) - 系统编程语言

---

**不再来迟** - 让守时成为习惯 ⏰
