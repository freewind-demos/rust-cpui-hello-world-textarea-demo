// 从 cpui 引入应用入口所需的三个类型：App trait、Options 窗口选项、Ui 界面上下文
use cpui::{App, Options, Ui};

// 应用状态用结构体表示；本 demo 只需要一个字符串保存输入框里的内容
#[derive(Default)] // 派生 Default，让 State 可以用 State::default() 直接创建，字符串字段默认为空
struct State {
    // textarea 会把用户输入的文字实时写回这个字段
    text: String,
}

// 为 State 实现 App trait，cpui 每帧都会调用 ui 方法重绘窗口
impl App for State {
    // ui 方法负责描述这一帧窗口里要显示什么控件
    fn ui(&mut self, ui: &mut Ui<'_>) {
        // 用一列作为根布局并占满窗口宽度，四周留出 16 像素内边距
        ui.column().w_fill().p(16).children(|ui| {
            // 放置唯一的多行文本输入框：textarea 默认 3 行，这里用 multiline 扩到 24 行
            ui.textarea(&mut self.text) // 输入框直接绑定状态里的 text 字段，内容随输入实时更新
                .multiline(24) // 设置为多行文本框，可显示 24 行并按回车换行
                .w_fill(); // 让输入框占满这一列的剩余宽度
        });
    }
}

// 程序入口：返回 Result，出错时由标准库负责打印错误
fn main() -> Result<(), cpui::Error> {
    // 创建一个标题为 "Textarea" 的窗口选项
    let options = Options::new("Textarea");
    // 启动 cpui 事件循环，把 State 作为应用状态交给它，窗口关闭后函数返回
    cpui::run(options, State::default())
}
