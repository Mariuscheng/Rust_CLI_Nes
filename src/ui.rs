mod game;
mod hex_editor;
mod menu;
mod popup;
mod ram_watch;

use crate::app::App;
pub use menu::MenuAreas;
use ratatui::{
    Frame,
    layout::{Constraint, Flex, Layout},
};

pub fn render(frame: &mut Frame, app: &mut App) -> MenuAreas {
    let [root] = Layout::vertical([Constraint::Max(32)])
        .flex(Flex::Center)
        .areas(frame.area());
    let [root] = Layout::horizontal([Constraint::Max(100)])
        .flex(Flex::Center)
        .areas(root);
    // 第 1 刀：切整個視窗 -> outer[0] 是 Menu，outer[1] 是下面主區
    let [menu_area, main_area] =
        Layout::vertical([Constraint::Length(3), Constraint::Fill(1)]).areas(root);

    // 第 2 刀：只切 outer[1] -> main[0] 是 Game，main[1] 是右邊欄
    let [game_area, right_area] =
        Layout::horizontal([Constraint::Percentage(60), Constraint::Percentage(40)])
            .areas(main_area);

    // 第 3 刀：只切 main[1] -> right[0] 是 Reward，right[1] 是 Array
    // 🎯 你來寫！（方向是 vertical，上下各 Percentage(50)）
    let [reward_area, vram_array_area] =
        Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(right_area);

    app.hex_area = vram_array_area;
    hex_editor::render(frame, vram_array_area, app);

    // 畫出 4 個區域的邊框
    let menu_areas = menu::render(frame, menu_area, app);
    ram_watch::render(frame, reward_area, app);
    game::render(frame, game_area, app);

    popup::render(frame, app);
    menu_areas

    //let info = format!(
    //    "Mouse: ({}, {})\nEvent: {}\n\nPress 'q' to quit, Active Menu: {:?}\nLoaded ROM: {:?}\nFrame: {}",
    //    app.mouse_x, app.mouse_y, app.last_event, app.active_menu, app.loaded_rom, app.frame_count
    //);
}
