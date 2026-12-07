# rust-cpui-hello-world-textarea-demo

## 简介

这是一个最小的 cpui 桌面应用示例。cpui 是一个用 Rust 编写的即时模式 UI 框架，界面在 CPU 上渲染，不依赖 GPU 上下文。本 demo 启动后只显示一个窗口，窗口里只有一个多行文本输入框，你可以在里面写字。它的目的很简单：验证 cpui 能够在你的机器上编译，并成功跑出一个可交互的窗口。

## 快速开始

### 环境要求

需要一台能运行图形界面的桌面系统，以及 Rust 工具链（rustc 与 cargo，版本 1.89 或更高）。本机已装的 1.96.1 版本满足要求。依赖只有 cpui 0.1.4，首次编译时 cargo 会自行从 crates.io 拉取。

### 运行命令

在本目录中执行 `cargo run`：

```
cargo run
```

首次运行会先下载并编译依赖，等待片刻后桌面上出现标题为 Textarea 的窗口，点击输入框即可写字。如果只想检查编译而不启动窗口，执行 `cargo build`。

## 注意事项

本 demo 刻意只放一个输入框，没有按钮、计数或其他控件，也没有任何说明文字，这是为了把重点放在「cpui 能不能编译并跑出窗口」上。窗口关闭即程序退出。

## 教程

### 关键概念

cpui 采用即时模式：你不预先创建一棵长期存在的控件树，而是在每一帧的 `ui` 回调里重新描述界面要画什么。应用的状态由你自己用一个结构体保存，这里就是 `State`。控件通过接收状态字段的可变引用来读写数据，例如输入框拿到 `&mut String` 后，会把用户的输入直接写回这个字符串。程序的入口是 `cpui::run`，它负责创建窗口、进入事件循环并反复调用你的 `ui` 方法。

### demo 原理

状态结构体 `State` 只有一个 `text` 字段，用来存放输入框里的文字。为其实现 `App` trait 后，就得到了一个可以被 `cpui::run` 驱动的应用。每一帧，`ui` 方法先用一列铺满窗口并留出内边距，然后在这一列里放入唯一的多行输入框。输入框通过 `&mut self.text` 与状态绑定，用户输入时文字实时写回状态，下一帧再据此重绘，如此循环。除此之外窗口里没有任何其他元素。

### 关键代码解读

`use cpui::{App, Options, Ui};` 引入实现应用所需的三个类型：`App` 是应用必须实现的 trait，`Options` 描述窗口选项，`Ui` 是每帧拿到的绘图上下文。

`#[derive(Default)] struct State { text: String }` 定义应用状态。派生 `Default` 让 `text` 一开始是空字符串，也让我们能用 `State::default()` 创建初始状态。

`impl App for State` 里的 `fn ui(&mut self, ui: &mut Ui<'_>)` 是全部界面逻辑所在。其中 `ui.column().w_fill().p(16).children(|ui| { ... })` 建立占满窗口、四周留 16 像素内边距的根布局。

`ui.textarea(&mut self.text).multiline(24).w_fill();` 是核心一行。`textarea` 是 cpui 提供的多行文本框方法，它接收一个 `&mut String` 作为要编辑的内容，本身等价于单行输入框加三行高度；这里再用 `multiline(24)` 把它扩到 24 行，`w_fill` 让它占满可用宽度。因为直接传入了状态的 `&mut self.text`，写字这件事不需要任何额外代码。

`fn main() -> Result<(), cpui::Error>` 中，`Options::new("Textarea")` 造出一个标题为 Textarea 的窗口选项，最后 `cpui::run(options, State::default())` 把选项和初始状态交给 cpui，启动窗口与事件循环。函数返回 `Result`，编译或运行时的问题都会以 `cpui::Error` 的形式暴露出来。
