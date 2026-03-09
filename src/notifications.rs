use chrono::{Datelike, Local};
use notify_rust::Notification;
use rodio::{Decoder, OutputStream, Sink};
use std::io::Cursor;

pub struct Notifier {
    // Keep the stream alive
    _stream: OutputStream,
    sink: Sink,
}

impl Notifier {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (_stream, stream_handle) = OutputStream::try_default()?;
        let sink = Sink::try_new(&stream_handle)?;
        Ok(Self { _stream, sink })
    }

    pub fn play_alarm(&self) {
        // If sound is already playing, appending will queue it up or play it depending on sink state
        if self.sink.empty() {
            let day = Local::now().day();
            
            // Embed audio files at compile time
            let audio_data: &[u8] = if day % 2 == 0 {
                include_bytes!("../assets/arabian-style-soundtrack.wav")
            } else {
                include_bytes!("../assets/laser_retro_arcade_disco.wav")
            };

            // Play from memory cursor instead of opening a file
            let cursor = Cursor::new(audio_data);
            if let Ok(source) = Decoder::new(cursor) {
                self.sink.append(source);
                self.sink.play();
            }
        }
    }

    pub fn stop_alarm(&self) {
        // Pause first, then clear the queue to prevent immediate playback on next play
        self.sink.pause();
        self.sink.clear();
    }

    pub fn show_desktop_notification(&self, message: &str) {
        let _ = Notification::new()
            .summary("Pomodoro Timer")
            .body(message)
            .appname("pomodoro-cli")
            // Optional: specify an icon
            //.icon("dialog-information")
            .timeout(0) // 0 implies never timeout on some desktop environments (e.g KDE, Gnome)
            .show();
    }
}
