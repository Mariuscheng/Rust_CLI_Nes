use crate::audio::AudioPlayer;
use crate::ui::{self, MenuAreas};

use crossterm::terminal::{BeginSynchronizedUpdate, EndSynchronizedUpdate};
use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, MouseButton,
        MouseEventKind,
    },
    execute,
};

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use nes_core::{Button, Cartridge, NesConsole};

use image::{DynamicImage, RgbImage};
use ratatui::DefaultTerminal;
use ratatui::layout::{Position, Rect};
use ratatui_image::{picker::Picker, protocol::StatefulProtocol};

#[derive(Default)]
pub struct App {
    pub mouse_x: u16,
    pub mouse_y: u16,
    pub last_event: String,
    pub should_quit: bool,
    pub active_menu: ActiveMenu,
    pub menu_areas: MenuAreas,
    pub roms: Vec<PathBuf>,
    pub selected_rom: usize,
    pub loaded_rom: Option<PathBuf>,
    pub console: Option<NesConsole>,
    pub frame_buf: Vec<u32>,
    pub frame_count: u64,
    pub picker: Option<Picker>,
    pub image_state: Option<StatefulProtocol>,
    pub watches: Vec<WatchEntry>,
    pub hex_scroll: usize, // 目前捲到第幾行（每行 8 bytes，共 256 行）
    pub hex_area: Rect,    // Hex Editor 區塊的位置（用來判斷滑鼠有沒有停在上面）
    pub hex_selected: Option<u16>,
    pub audio: Option<AudioPlayer>,
}

#[derive(Debug, Clone)]
pub struct WatchEntry {
    pub addr: u16,
    pub label: String,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ActiveMenu {
    #[default]
    None,
    Rom,
    Control,
    Help,
}

impl App {
    fn refresh_roms(&mut self) {
        self.roms = Self::scan_nes_roms(Path::new("."));
        self.selected_rom = 0;
    }

    fn load_rom(&mut self, path: &Path) {
        match Cartridge::from_file(&path.to_string_lossy()) {
            Ok(cart) => {
                if let Some(audio) = &self.audio {
                    audio.clear();
                }
                self.console = Some(NesConsole::from_cartridge(cart));
                self.frame_buf = vec![0; 256 * 240];
                self.frame_count = 0;
                self.loaded_rom = Some(path.to_path_buf());
                self.active_menu = ActiveMenu::None;
                self.watches = Self::default_watches();
            }
            Err(err) => {
                self.last_event = format!("ROM 載入失敗: {err}");
            }
        }
    }

    fn default_watches() -> Vec<WatchEntry> {
        vec![
            WatchEntry {
                addr: 0x006D,
                label: "X Page".into(),
            },
            WatchEntry {
                addr: 0x0086,
                label: "Player X".into(),
            },
            WatchEntry {
                addr: 0x00CE,
                label: "Player Y".into(),
            },
            WatchEntry {
                addr: 0x075A,
                label: "Lives".into(),
            },
            WatchEntry {
                addr: 0x075E,
                label: "Coins".into(),
            },
            WatchEntry {
                addr: 0x0756,
                label: "Powerup".into(),
            },
        ]
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        execute!(io::stdout(), EnableMouseCapture)?;
        let result = self.event_loop(terminal);
        execute!(io::stdout(), DisableMouseCapture)?;
        result
    }

    fn map_key_to_button(code: KeyCode) -> Option<Button> {
        match code {
            KeyCode::Up => Some(Button::Up),
            KeyCode::Char('z' | 'Z') => Some(Button::A), // A（跳躍）
            KeyCode::Down => Some(Button::Down),
            KeyCode::Left => Some(Button::Left),
            KeyCode::Right => Some(Button::Right),
            KeyCode::Char('x' | 'X') => Some(Button::B),
            KeyCode::Enter => Some(Button::Start),
            KeyCode::Tab => Some(Button::Select),
            _ => None,
        }
    }

    fn event_loop(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        let frame_time = Duration::from_nanos(16_639_280); // 精準 NES 60.0988 Hz
        let mut next_frame = Instant::now();
        let mut areas = MenuAreas::default();

        while !self.should_quit {
            // 1. 畫出目前畫面
            execute!(io::stdout(), BeginSynchronizedUpdate)?;
            terminal.draw(|frame| {
                areas = ui::render(frame, self);
            })?;
            execute!(io::stdout(), EndSynchronizedUpdate)?;
            self.menu_areas = areas;

            // 2. 在下一幀時間到之前，把所有時間拿來即時處理滑鼠與鍵盤！
            while let Some(remain) = next_frame.checked_duration_since(Instant::now()) {
                if event::poll(remain)? {
                    self.handle_events()?;
                }
            }
            next_frame += frame_time;
            // 如果剛開完彈窗或視窗拖曳導致落後太多，重新對齊，不要突然快轉補幀！
            if next_frame < Instant::now() {
                next_frame = Instant::now();
            }

            // 3. 準時推進 1 幀 NES！
            if self.active_menu == ActiveMenu::None
                && let Some(console) = &mut self.console
            {
                console.step_frame();
                let samples = console.drain_audio_samples();
                if let Some(audio) = &self.audio {
                    audio.push_samples(samples);
                }
                console.read_frame_buffer(&mut self.frame_buf);
                if self.frame_count % 2 == 0
                    && let Some(picker) = &self.picker
                {
                    let img = Self::frame_to_image(&self.frame_buf);
                    self.image_state = Some(picker.new_resize_protocol(img));
                }
                self.frame_count += 1;
            }
        }
        Ok(())
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key) => {
                // ① 遊戲進行中（沒開彈窗）-> 把按鍵的「按下/放開」送進 NES 手把
                if self.active_menu == ActiveMenu::None
                    && let Some(btn) = Self::map_key_to_button(key.code)
                    && let Some(console) = &mut self.console
                    && self.hex_selected.is_none()
                {
                    match key.kind {
                        KeyEventKind::Press => console.set_button(btn, true),
                        KeyEventKind::Release => console.set_button(btn, false),
                        _ => {}
                    }
                }

                // ② UI 快捷鍵（只看「按下 Press」）
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') => self.should_quit = true,
                        KeyCode::Esc => {
                            self.active_menu = ActiveMenu::None;
                            self.hex_selected = None;
                        }
                        KeyCode::Up if self.active_menu == ActiveMenu::Rom => {
                            self.selected_rom = self.selected_rom.saturating_sub(1);
                        }
                        KeyCode::Down if self.active_menu == ActiveMenu::Rom => {
                            if self.selected_rom + 1 < self.roms.len() {
                                self.selected_rom += 1;
                            }
                        }
                        KeyCode::Enter if self.active_menu == ActiveMenu::Rom => {
                            if let Some(path) = self.roms.get(self.selected_rom).cloned() {
                                self.load_rom(&path);
                            }
                        }
                        KeyCode::Char('p') => {
                            if let Some(picker) = &mut self.picker {
                                let next = picker.protocol_type().next();
                                picker.set_protocol_type(next);
                            }
                        }
                        KeyCode::Char(c) if self.hex_selected.is_some() => {
                            if let Some(digit) = c.to_digit(16)
                                && let Some(addr) = self.hex_selected
                                && let Some(console) = &mut self.console
                            {
                                let current = console.ram()[addr as usize];

                                let new_val = (current << 4) | (digit as u8);
                                console.write_ram_byte(addr, new_val);
                            }
                        }
                        _ => {}
                    }
                }
            }
            Event::Mouse(mouse) => {
                self.mouse_x = mouse.column;
                self.mouse_y = mouse.row;
                self.last_event = format!("{:?}", mouse.kind);
                let pos = Position::new(mouse.column, mouse.row);

                // 1. 滾輪捲動 Hex Editor
                if self.hex_area.contains(pos) {
                    match mouse.kind {
                        MouseEventKind::ScrollUp => {
                            self.hex_scroll = self.hex_scroll.saturating_sub(3);
                        }
                        MouseEventKind::ScrollDown => {
                            self.hex_scroll = (self.hex_scroll + 3).min(255);
                        }
                        _ => {}
                    }
                }

                // 2. 左鍵點擊：依序檢查 Menu 3 顆按鈕 ➔ Hex Editor 某個 byte ➔ 點外面取消選取
                if mouse.kind == MouseEventKind::Down(MouseButton::Left) {
                    if self.menu_areas.rom.contains(pos) {
                        self.active_menu = ActiveMenu::Rom;
                        self.refresh_roms();
                    } else if self.menu_areas.control.contains(pos) {
                        self.active_menu = ActiveMenu::Control;
                    } else if self.menu_areas.help.contains(pos) {
                        self.active_menu = ActiveMenu::Help;
                    } else if self.hex_area.width > 2 && self.hex_area.height > 2 {
                        let inner = Rect::new(
                            self.hex_area.x + 1,
                            self.hex_area.y + 1,
                            self.hex_area.width - 2,
                            self.hex_area.height - 2,
                        );
                        if inner.contains(pos) {
                            let rel_row = (mouse.row - inner.y) as usize;
                            let rel_col = (mouse.column - inner.x) as usize;
                            if rel_col >= 6 {
                                let offset = (rel_col - 6) / 3;
                                let addr = (self.hex_scroll + rel_row) * 8 + offset;
                                if offset < 8 && addr < 2048 {
                                    self.hex_selected = Some(addr as u16);
                                }
                            }
                        } else {
                            self.hex_selected = None;
                        }
                    }
                }
            }
            _ => {}
        }

        Ok(())
    }
    fn scan_nes_roms(dir: &Path) -> Vec<PathBuf> {
        let mut roms = Vec::new();
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let is_nes = path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("nes"));
                if path.is_file() && is_nes {
                    roms.push(path);
                }
            }
        }
        roms.sort();
        roms
    }

    fn frame_to_image(pixels: &[u32]) -> DynamicImage {
        let mut rgb = Vec::with_capacity(256 * 240 * 3);
        for &p in pixels {
            rgb.push(((p >> 16) & 0xFF) as u8);
            rgb.push(((p >> 8) & 0xFF) as u8);
            rgb.push((p & 0xFF) as u8);
        }
        let buf = RgbImage::from_raw(256, 240, rgb).unwrap_or_default();
        DynamicImage::ImageRgb8(buf)
    }
}
