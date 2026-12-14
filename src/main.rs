mod app;
mod audio;
mod ui;

use ratatui_image::picker::{Picker, ProtocolType};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let mut picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());
    picker.set_protocol_type(ProtocolType::Sixel);
    let mut app = app::App::default();
    app.picker = Some(picker);
    app.audio = audio::AudioPlayer::new();
    ratatui::run(|terminal| app.run(terminal))?;
    Ok(())
}
