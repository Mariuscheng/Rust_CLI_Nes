use crate::app::{ActiveMenu, App};
use ratatui::{
    Frame,
    layout::{Constraint, Flex, Layout, Rect},
    style::Style,
    widgets::{Block, Clear, List, ListState, Paragraph},
};

fn render_text(frame: &mut Frame, area: Rect, title: &str, content: &str) {
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(content).block(Block::bordered().title(title)),
        area,
    );
}

fn render_rom_list(frame: &mut Frame, area: Rect, app: &App) {
    // 如果資料夾裡沒有 .nes 檔，友善提示一下
    if app.roms.is_empty() {
        render_text(
            frame,
            area,
            " Load ROM ",
            "目前資料夾找不到 .nes 檔案\n\n按 Esc 關閉",
        );
        return;
    }

    // 只取出檔名顯示（例如 "Mario.nes" 而不是 "./Mario.nes"）
    let items = app.roms.iter().map(|path| {
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("???")
    });

    let list = List::new(items)
        .block(Block::bordered().title(" Load ROM (↑/↓ 選擇, Enter 載入) "))
        .highlight_style(Style::new().black().on_cyan().bold())
        .highlight_symbol("▶ ");

    let mut state = ListState::default().with_selected(Some(app.selected_rom));
    frame.render_stateful_widget(list, area, &mut state);
}

pub fn render(frame: &mut Frame, app: &App) {
    if app.active_menu == ActiveMenu::None {
        return;
    }

    let popup_area = centered_rect(frame.area(), 50, 40);
    frame.render_widget(Clear, popup_area);

    match app.active_menu {
        ActiveMenu::None => {}
        ActiveMenu::Rom => render_rom_list(frame, popup_area, app),
        ActiveMenu::Control => render_text(
            frame,
            popup_area,
            " Controls ",
            "方向鍵：移動\nZ / X：A / B 鍵\n\n按 Esc 關閉",
        ),
        ActiveMenu::Help => render_text(
            frame,
            popup_area,
            " Help ",
            "點擊上方 Menu 開啟功能\n按 Esc 關閉彈窗\n按 q 離開程式",
        ),
    }
}

fn centered_rect(area: Rect, percent_x: u16, percent_y: u16) -> Rect {
    let [vertical] = Layout::vertical([Constraint::Percentage(percent_y)])
        .flex(Flex::Center)
        .areas(area);
    let [centered] = Layout::horizontal([Constraint::Percentage(percent_x)])
        .flex(Flex::Center)
        .areas(vertical);
    centered
}
