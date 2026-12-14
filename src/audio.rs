use nes_core::constants::DEFAULT_SAMPLE_RATE;
use rodio::{OutputStream, Sink, buffer::SamplesBuffer};

pub struct AudioPlayer {
    _stream: OutputStream, // 👈 必須留在 struct 裡！離開作用域被 drop 掉就會沒聲音
    sink: Sink,
}

impl AudioPlayer {
    pub fn new() -> Option<Self> {
        let (stream, handle) = OutputStream::try_default().ok()?;
        let sink = Sink::try_new(&handle).ok()?;
        Some(Self {
            _stream: stream,
            sink,
        })
    }

    pub fn push_samples(&self, samples: Vec<f32>) {
        // 緩衝區排隊超過 6 幀（約 0.1 秒）就略過，避免聲音延遲
        if samples.is_empty() || self.sink.len() > 6 {
            return;
        }
        let source = SamplesBuffer::new(1, DEFAULT_SAMPLE_RATE, samples);
        self.sink.append(source);
    }

    pub fn clear(&self) {
        self.sink.clear();
        self.sink.play(); // rodio 的 clear() 會順便暫停，所以要再呼叫 play()！
    }
}
