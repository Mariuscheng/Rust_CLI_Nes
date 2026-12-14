use crate::app::App;
use ratatui::{
    Frame,
    layout::Rect,
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, Paragraph},
};

const BYTES_PER_ROW: usize = 8;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let title = match app.hex_selected {
        Some(addr) => format!(" Hex Editor (編輯 ${addr:04X} | 0-9/A-F 改值, Esc 取消) "),
        None => format!(" Hex Editor (Row {:03}/256) ", app.hex_scroll),
    };

    let block = Block::bordered().title(title);

    let Some(console) = &app.console else {
        frame.render_widget(Paragraph::new("尚未載入 ROM").block(block), area);
        return;
    };

    let inner = block.inner(area);
    let visible_rows = inner.height as usize;
    let total_rows = console.ram().len() / BYTES_PER_ROW; // 2048 / 8 = 256 行
    let end_row = (app.hex_scroll + visible_rows).min(total_rows);

    let ram = console.ram();
    let mut lines = Vec::with_capacity(visible_rows);

    for row in app.hex_scroll..end_row {
        let base_addr = row * BYTES_PER_ROW;
        let mut spans = Vec::with_capacity(BYTES_PER_ROW + 1);

        // 位址欄（黃色）：例如 "0080: "
        spans.push(Span::from(format!("{base_addr:04X}: ")).yellow());

        // 8 個 byte：00 用暗灰，非 00 用亮青！
        for offset in 0..BYTES_PER_ROW {
            let addr = (base_addr + offset) as u16;
            let byte = ram[base_addr + offset];
            let text = format!("{byte:02X} ");
            if app.hex_selected == Some(addr) {
                spans.push(Span::from(text).black().on_yellow().bold());
            } else if byte == 0 {
                spans.push(Span::from(text).dark_gray());
            } else {
                spans.push(Span::from(text).cyan());
            }
        }

        lines.push(Line::from(spans));
    }

    frame.render_widget(Paragraph::new(lines).block(block), area);
}
