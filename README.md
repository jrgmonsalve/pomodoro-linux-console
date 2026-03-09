# Pomodoro CLI (Rust Edition)

A high-performance, low-resource Pomodoro timer built with Rust. This application runs entirely in the terminal, providing visual progress and system-level alerts (audio and visual) for maximum productivity.

---

## 🚀 Features
* **Ultra-low resource consumption:** Built with Rust for maximum efficiency.
* **Terminal UI:** Clean and focused interface.
* **System Notifications:** Native visual alerts using DBus.
* **Audio Alerts:** High-performance sound triggers at the end of each interval.
* **Cross-platform potential:** Core logic designed for portability.

---

## 🛠 Prerequisites (Ubuntu/Debian)

Before building the project, ensure your system has the necessary C-libraries for audio and notification support:

```bash
sudo apt update
sudo apt install build-essential pkg-config libasound2-dev libdbus-1-dev
```

---

## 🦀 Development Setup

### 1. Install Rust
If you haven't installed Rust yet, use the official installer:

```bash
curl --proto '=https' --tlsv1.2 -sSf [https://sh.rustup.rs](https://sh.rustup.rs) | sh
```

### 2. Clone and Initialize
```bash
git clone <your-repository-url>
cd pomodoro-cli
```

### 3. Workflow Commands

* **Check for errors:** `cargo check`
* **Run in development:** `cargo run`

### 4. Build and Install Release Binary

To generate the final optimized executable with the audio assets embedded, run:

```bash
cargo build --release
```

The compiled binary will be located at `./target/release/pomodoro-cli`.

To install it so you can run `pomodoro-cli` from anywhere in your terminal, copy the binary to your local binaries folder:

```bash
sudo cp target/release/pomodoro-cli /usr/local/bin/
```

---

## 📦 Key Dependencies

* `ratatui`: For the Terminal User Interface (TUI).
* `rodio`: To handle cross-platform audio playback.
* `notify-rust`: To trigger desktop notifications.

---

## 📂 Project Structure
```text
.
├── src/
│   ├── main.rs          # Application entry point & TUI loop
│   ├── timer.rs         # Core logic for Pomodoro intervals
│   └── notifications.rs # Logic for audio and visual alerts
├── assets/              # Sound files (.wav)
└── Cargo.toml           # Project manifest and dependencies
```

---

## 📝 Maintenance Notes
* **Audio issues?** Ensure `libasound2-dev` is installed and the user is in the `audio` group.
* **Notification issues?** Check if a notification daemon (like `dunst` or the default GNOME/KDE one) is running.

## 💡 Useful Rust Commands

These are the most common commands you'll use during the development of this Pomodoro app:

### Project Management
* `cargo new <name>`: Create a new Rust project.
* `cargo update`: Update all dependencies listed in `Cargo.lock`.

### Development Cycle
* `cargo check`: Quickly analyze the code for errors without generating a binary. Faster than `build`.
* `cargo run`: Compile and run the application in one step (Debug mode).
* `cargo build`: Compile the project in **Debug mode** (includes debug info, slower execution).
* `cargo build --release`: Compile the project in **Release mode** (optimized for performance, no debug info).

### Code Quality & Docs
* `cargo fmt`: Automatically format your code according to the Rust style guide.
* `cargo clippy`: The Rust linter. It catches common mistakes and suggests better ways to write your code.
* `cargo doc --open`: Generate documentation for the project and all its dependencies, and open it in your browser.

### Maintenance
* `rustup update`: Update the Rust compiler and tools to the latest stable version.
```bash
# Example of a typical dev flow:
cargo fmt     # Clean up code
cargo clippy  # Check for smells
cargo run     # Test the logic
```

### URL sounds
https://freesound.org/people/MusicByMisterbates/sounds/720982/