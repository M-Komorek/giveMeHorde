# Give me horde!

A tiny desktop app that presses the Enter key every 2–6 seconds. Start and Stop buttons, a live status, and a press counter.

The interval was found by trial and error: anything shorter seems to get noticed by Blizzard and logs you out.

## Download

Get the latest build from the [Releases page](https://github.com/M-Komorek/giveMeHorde/releases/tag/v0.1.1):

- **Windows:** `give-me-horde-windows-x86_64.exe`. Double-click to run.
- **Linux:** `give-me-horde-linux-x86_64.tar.gz`. Extract and run `./enter_clicker`.

## Usage

1. Open the app and press **Start**.
2. Click into the window that should receive the key presses.
3. To stop, click back on the app and press **Stop**.

The counter resets each time you press Start.

## Notes

- **Windows SmartScreen:** the `.exe` is unsigned, so Windows may show "Windows protected your PC". Click **More info**, then **Run anyway**.
- **Admin windows:** a normal program can't send keys to a window running as administrator. If the target does, run this app as administrator too.
- **Linux:** the Linux build uses the Wayland backend.

## Build from source

Requires [Rust](https://rustup.rs). On Linux you also need the `libxkbcommon` and Wayland development packages.

```
cargo run --release
```
