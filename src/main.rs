use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph},
    Terminal,
};
use std::{
    io::{self, stdout, Stdout},
    time::Duration,
};
use tokio::sync::mpsc;

pub mod notifications;

use notifications::Notifier;

#[derive(PartialEq, Debug)]
pub enum AppState {
    SettingTime,
    Running,
    Paused,
    Finished,
}

pub struct App {
    pub state: AppState,
    pub should_quit: bool,
    pub initial_time: Duration,
    pub time_remaining: Duration,
    pub input_buffer: String,
    pub notifier: Option<Notifier>,
}

impl App {
    pub fn new() -> Self {
        let initial_time = Duration::from_secs(25 * 60); // 25 minutes
        let notifier = Notifier::new().ok();
        Self {
            state: AppState::SettingTime,
            should_quit: false,
            initial_time,
            time_remaining: initial_time,
            input_buffer: String::new(),
            notifier,
        }
    }

    pub fn handle_key(&mut self, key: event::KeyEvent) {
        // Ignore KeyRelease events, primarily an issue on Windows
        if key.kind != KeyEventKind::Press {
            return;
        }

        // Q: Quit
        if key.code == KeyCode::Char('q') || key.code == KeyCode::Char('Q') {
            self.should_quit = true;
            return;
        }

        // Esc: Return to SettingTime mode
        if key.code == KeyCode::Esc {
            self.state = AppState::SettingTime;
            return;
        }

        // Ctrl + R: Reset timer
        if key.code == KeyCode::Char('r') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.reset_timer();
            return;
        }

        // Ctrl + S: Toggle Start/Pause
        if key.code == KeyCode::Char('s') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.toggle_start_pause();
            return;
        }

        if self.state == AppState::SettingTime {
            match key.code {
                KeyCode::Char(c) if c.is_ascii_digit() || c == ':' => {
                    if self.input_buffer.len() < 5 { // Max "99:59"
                        self.input_buffer.push(c);
                    }
                }
                KeyCode::Backspace => {
                    self.input_buffer.pop();
                }
                KeyCode::Enter => {
                    if !self.input_buffer.is_empty() {
                        let parts: Vec<&str> = self.input_buffer.split(':').collect();
                        let mut total_secs: u64 = 0;

                        if parts.len() == 1 {
                            // If just minutes were provided e.g. "25"
                            if let Ok(mins) = parts[0].parse::<u64>() {
                                total_secs = mins * 60;
                            }
                        } else if parts.len() == 2 {
                            // If mm:ss provided e.g "25:30"
                            let m = parts[0].parse::<u64>().unwrap_or(0);
                            let s = parts[1].parse::<u64>().unwrap_or(0);
                            total_secs = (m * 60) + s;
                        }

                        if total_secs > 0 {
                            let duration = Duration::from_secs(total_secs);
                            self.initial_time = duration;
                            self.time_remaining = duration;
                        }
                    }
                    self.input_buffer.clear();
                }
                _ => {}
            }
        }
        // Crtl + S in Finished mode stops alarm and goes to SettingTime
        if self.state == AppState::Finished {
            if key.code == KeyCode::Char('s') && key.modifiers.contains(KeyModifiers::CONTROL)
               || key.code == KeyCode::Enter 
               || key.code == KeyCode::Esc {
                if let Some(notifier) = &self.notifier {
                    notifier.stop_alarm();
                }
                self.reset_timer();
                return;
            }
        }
    }

    fn toggle_start_pause(&mut self) {
        match self.state {
            AppState::SettingTime => self.state = AppState::Running,
            AppState::Running => self.state = AppState::Paused,
            AppState::Paused => self.state = AppState::Running,
            AppState::Finished => {},
        }
    }

    fn reset_timer(&mut self) {
        self.time_remaining = self.initial_time;
        self.state = AppState::SettingTime;
        if let Some(notifier) = &self.notifier {
            notifier.stop_alarm();
        }
    }

    pub fn on_tick(&mut self) {
        if self.state == AppState::Finished {
            if let Some(notifier) = &self.notifier {
                // Ensure the alarm continues to play if empty
                notifier.play_alarm();
            }
        }

        if self.state == AppState::Running {
            let tick = Duration::from_millis(250);
            if let Some(remaining) = self.time_remaining.checked_sub(tick) {
                self.time_remaining = remaining;
                if self.time_remaining.is_zero() {
                    self.trigger_finished();
                }
            } else {
                self.time_remaining = Duration::ZERO;
                self.trigger_finished();
            }
        }
    }
    
    fn trigger_finished(&mut self) {
        self.state = AppState::Finished;
        if let Some(notifier) = &self.notifier {
            notifier.show_desktop_notification("Time is up! Take a break.");
            notifier.play_alarm();
        }
    }
}

/// Helper struct to manage terminal initialization and cleanup safely
struct Tui {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl Tui {
    fn new() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let terminal = Terminal::new(backend)?;
        Ok(Self { terminal })
    }

    fn draw(&mut self, app: &App) -> io::Result<()> {
        self.terminal.draw(|f| {
            let size = f.size();
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .margin(2)
                .constraints([Constraint::Length(3), Constraint::Min(0)].as_ref())
                .split(size);

            let title_block = Block::default()
                .borders(Borders::ALL)
                .title(" Pomodoro CLI (Rust Edition) ");

            let time_secs = app.time_remaining.as_secs();
            let minutes = time_secs / 60;
            let seconds = time_secs % 60;
            let time_display = format!("{:02}:{:02}", minutes, seconds);

            let state_text = match app.state {
                AppState::SettingTime => {
                    let mut text = format!("State: Setting Time\n\n");
                    if app.input_buffer.is_empty() {
                        text.push_str(&format!("Current timer: {}\nType mm:ss and press Enter.", time_display));
                    } else {
                        text.push_str(&format!("Set custom time (mm:ss): {}\nPress Enter to confirm.", app.input_buffer));
                    }
                    text.push_str("\n\n[Ctrl + S]: Start | [Q]: Quit");
                    text
                },
                AppState::Running => format!("State: Running\n\n{}\n\n[Ctrl + S]: Pause | [Ctrl + R]: Reset | [Esc]: Setting Mode", time_display),
                AppState::Paused => format!("State: Paused\n\n{}\n\n[Ctrl + S]: Resume | [Ctrl + R]: Reset | [Esc]: Setting Mode", time_display),
                AppState::Finished => format!("State: Finished!\n\nTIME'S UP!\n\nPress [Enter], [Esc], or [Ctrl + S] to stop the alarm."),
            };

            let paragraph = Paragraph::new(state_text)
                .block(title_block)
                .alignment(Alignment::Center);

            f.render_widget(paragraph, chunks[1]);
        })?;
        Ok(())
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(self.terminal.backend_mut(), LeaveAlternateScreen);
        let _ = self.terminal.show_cursor();
    }
}

pub enum AppEvent {
    Tick,
    Key(event::KeyEvent),
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let mut app = App::new();
    
    // Tui creation takes over terminal and will cleanup automatically on drop
    let mut tui = Tui::new()?;

    let (tx, mut rx) = mpsc::unbounded_channel();
    let tick_rate = Duration::from_millis(250);

    // Tick task
    let tx_tick = tx.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tick_rate);
        loop {
            interval.tick().await;
            if tx_tick.send(AppEvent::Tick).is_err() {
                break;
            }
        }
    });

    // Event task
    let tx_event = tx.clone();
    tokio::task::spawn_blocking(move || {
        loop {
            // Polling prevents blocking indefinitely, allowing clean shutdown if needed
            if let Ok(true) = event::poll(Duration::from_millis(100)) {
                if let Ok(Event::Key(key)) = event::read() {
                    // Send keys through channel. App state is checked in main loop.
                    if tx_event.send(AppEvent::Key(key)).is_err() {
                        break;
                    }
                }
            }
        }
    });

    // Main loop
    while !app.should_quit {
        tui.draw(&app)?;

        if let Some(event) = rx.recv().await {
            match event {
                AppEvent::Tick => {
                    app.on_tick();
                }
                AppEvent::Key(key) => {
                    app.handle_key(key);
                }
            }
        }
    }

    Ok(())
}
