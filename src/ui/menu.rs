use crate::app::{ActiveMenu, App};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Position, Rect},
    style::Stylize,
    widgets::{Block, Paragraph},
};

#[derive(Debug, Default, Clone, Copy)]
pub struct MenuAreas {
    pub rom: Rect,
    pub control: Rect,
    pub help: Rect,
}

pub fn render(frame: &mut Frame, area: Rect, app: &App) -> MenuAreas {
    // 1. 先算出外框「裡面」的區域，再把外框畫出去
    //    (Rust 所有權：render_widget 會把 block 拿走，所以 inner 要先算！)
    let block = Block::bordered().title(" Menu ");
    let inner = block.inner(area);
    let mouse_pos = Position::new(app.mouse_x, app.mouse_y);

    frame.render_widget(block, area);

    // 2. 把內部這 1 行水平切成 3 顆按鈕 + 右側留白 (_spacer 的底線代表「刻意不用，別報警告」)
    let [rom_btn, ctrl_btn, help_btn, _spacer] = Layout::horizontal([
        Constraint::Length(7),  // " [Rom] " 寬度 7
        Constraint::Length(11), // " [control] " 寬度 11
        Constraint::Length(8),  // " [help] " 寬度 8
        Constraint::Fill(1),    // 右邊剩下的全留白
    ])
    .spacing(2) // 按鈕之間留 2 格空隙
    .areas(inner);

    // 3. 把 3 顆按鈕畫上顏色（Stylize 提供 .black() / .on_cyan() / .on_yellow() / .on_green() 等）
    render_button(
        frame,
        rom_btn,
        " [Rom] ",
        app.active_menu == ActiveMenu::Rom,
        rom_btn.contains(mouse_pos),
    );
    render_button(
        frame,
        ctrl_btn,
        " [Control] ",
        app.active_menu == ActiveMenu::Control,
        ctrl_btn.contains(mouse_pos),
    );
    render_button(
        frame,
        help_btn,
        " [Help] ",
        app.active_menu == ActiveMenu::Help,
        help_btn.contains(mouse_pos),
    );
    MenuAreas {
        rom: rom_btn,
        control: ctrl_btn,
        help: help_btn,
    }
}

fn render_button(frame: &mut Frame, area: Rect, label: &str, is_active: bool, is_hovered: bool) {
    let btn = if is_active {
        Paragraph::new(label).black().on_white().bold() // 被點選：白底粗體
    } else if is_hovered {
        Paragraph::new(label).white().on_blue() // 滑鼠移上去：藍底白字
    } else {
        Paragraph::new(label).black().on_cyan() // 平常：青底黑字
    };
    frame.render_widget(btn, area);
}
