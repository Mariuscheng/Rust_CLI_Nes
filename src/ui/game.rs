use crate::app::App;
use ratatui::{
    Frame,
    layout::{Constraint, Flex, Layout, Rect},
    widgets::{Block, Paragraph},
};
use ratatui_image::{FilterType, Resize, StatefulImage};

pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    // 1. 把偵測到的協定（Sixel / Kitty / Halfblocks）印在標題上
    let proto = app
        .picker
        .as_ref()
        .map(|p| format!("{:?}", p.protocol_type()))
        .unwrap_or_else(|| "None".into());
    let title = format!(" Game Screen ({proto} | Frame: {}) ", app.frame_count);
    let block = Block::bordered().title(title);

    // 2. 還沒載入 ROM 時顯示提示
    if app.console.is_none() {
        frame.render_widget(
            Paragraph::new("請點擊上方 [Rom] 載入 .nes 遊戲\n\n按 'q' 離開").block(block),
            area,
        );
        return;
    }

    // 3. 畫外框，再用 StatefulImage 把高清畫面畫進 inner 裡！
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if let Some(image_state) = &mut app.image_state {
        let [screen_area] = Layout::vertical([Constraint::Max(24)])
            .flex(Flex::Center)
            .areas(inner);
        let [screen_area] = Layout::horizontal([Constraint::Max(56)])
            .flex(Flex::Center)
            .areas(screen_area);
        frame.render_stateful_widget(
            StatefulImage::default().resize(Resize::Scale(Some(FilterType::Nearest))),
            screen_area,
            image_state,
        );
    }
}
