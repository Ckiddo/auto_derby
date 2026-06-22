# auto_derby

`auto_derby` is an early Rust prototype for Android game automation. It uses
Bevy plus egui for the desktop UI, and talks to an Android emulator through
ADB.

## Android Emulator

This project is currently tested with MuMu Emulator. Start MuMu first, then
check that ADB can see the emulator:

```powershell
adb devices
```

The current code expects this device id:

```text
emulator-5554
```

The device list should contain:

```text
emulator-5554    device
```

If it shows `offline`, wait a few seconds and run `adb devices` again. If it
still stays offline, restart the MuMu emulator or restart the ADB server.

## Verify Screenshot Capture

The project contains a screenshot smoke test:

```powershell
cargo test test_capture_image -- --nocapture
```

You can also verify ADB screenshot capture directly:

```powershell
cmd /c "adb -s emulator-5554 exec-out screencap -p > mumu_screenshot.png"
```

A successful capture should produce a PNG file. In the latest local check, MuMu
returned a `910x1600` screenshot.

## Run The App

```powershell
cargo run
```

At this stage the app is still a prototype: the UI state model exists, and ADB
screenshot capture has been proven separately, but automatic recognition and
click execution are not wired into the main app yet.
