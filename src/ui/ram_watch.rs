use crate::app::App;
use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    style::Stylize,
    widgets::{Block, Paragraph, Row, Table},
};

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::bordered().title(" RAM Watch ");

    let Some(console) = &app.console else {
        frame.render_widget(Paragraph::new("尚未載入 ROM").block(block), area);
        return;
    };

    let ram = console.ram();
    let rows = app.watches.iter().map(|entry| {
        let val = ram.get(entry.addr as usize).copied().unwrap_or(0);
        Row::new([
            format!("${:04X}", entry.addr),
            entry.label.clone(),
            format!("{val:02X}"),
            val.to_string(),
        ])
    });

    let header = Row::new(["Addr", "Name", "Hex", "Dec"]).yellow().bold();
    let widths = [
        Constraint::Length(6),
        Constraint::Fill(1),
        Constraint::Length(5),
        Constraint::Length(5),
    ];

    let table = Table::new(rows, widths).header(header).block(block);
    frame.render_widget(table, area);
}
