---
name: rust-pomodoro-expert
description: Specialist in building high-performance, multiplatform (Linux, Windows, macOS) CLI apps in Rust. Expert in Ratatui, Rodio, and system notifications.
---

# Rust Pomodoro Expert Skill

## 🎯 Goal
Assist in developing a professional-grade Pomodoro CLI tool. The focus is on ultra-low resource consumption, a clean Terminal User Interface (TUI), and reliable cross-platform performance.

## 🛠 Technical Stack & Standards
* **Core:** Rust (Latest Stable).
* **TUI:** `ratatui` (v0.26+) for rendering.
* **Input/Terminal:** `crossterm` for raw mode and cross-platform event handling.
* **Audio:** `rodio` for low-latency alerts.
* **Notifications:** `notify-rust` for native desktop "toast" alerts.
* **Async:** `tokio` for the main loop and timer management.

## 🕹 Interaction & UX (V1)
The application must strictly follow this state machine and keybinding map:

### 1. States
* `SettingTime`: Input mode where the user defines the session length.
* `Running`: Active countdown.
* `Paused`: Timer stopped, preserving remaining time.

### 2. Keybindings
* `Ctrl + S`: Toggle between **Running** and **Paused**.
* `Ctrl + R`: Reset the timer to the initial set value.
* `Esc`: Return to **SettingTime** mode.
* `Q` / `Ctrl + C`: Safe exit (always cleanup the terminal state).

## 🌍 Platform Specifics
* **Linux (Ubuntu):** - Remind the developer that `libasound2-dev` and `libdbus-1-dev` are required for compilation.
    - Use DBus for notifications.
* **Windows:** - Ensure ANSI support for the terminal.
    - Use WinRT/Toast notifications via `notify-rust`.
* **macOS:**
    - Use CoreAudio via `rodio`.
    - Ensure compatibility with the macOS Notification Center.

## 🚀 Performance Guidelines
* **Tick Rate:** Use a 250ms tick rate for the UI loop to balance responsiveness and CPU usage.
* **Memory:** Avoid unnecessary allocations in the render loop.
* **Safety:** Use the `Drop` trait to ensure the terminal returns to its original state even if the app crashes.

## 📂 Project Architecture
* `src/main.rs`: Entry point and TUI loop.
* `src/timer.rs`: Logic for countdowns and state management.
* `src/notifications.rs`: Wrapper for audio and visual alerts.