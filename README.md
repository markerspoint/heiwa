![Heiwa](https://github.com/user-attachments/assets/5aa36739-76c8-4a34-9a9b-7e9272927f22)

# Heiwa

Heiwa is a desktop app that adds custom keyboard and mouse sounds while you work, play, or present.

## Highlights

- Real-time keyboard and mouse sound playback
- Global toggle hotkey: `Ctrl+Alt+M`
- Tray integration and desktop-first UX
- Custom soundpack import
- Theme and customization options
- Packaged Windows installer support (NSIS)

## Download

Get the latest installer from:

- [GitHub Releases](https://github.com/hainguyents13/heiwa/releases)

## Build From Source (Windows)

### Requirements

- Rust (stable toolchain)
- Dioxus CLI compatible with this project (`0.6.x`)

### Run Locally

```powershell
cargo run
```

### Build Release Binary

```powershell
cargo build --release
```

### Build Windows Installer (`.exe`)

If you are using the project-local CLI:

```powershell
.\tools\dx-0.6.3\dx.exe bundle --release --platform windows --package-types nsis
```

Installer output:

- `bundle/Heiwa_0.1.0_x64-setup.exe`

## Soundpack Format

Each soundpack folder should contain a config and audio files.

```text
my-pack/
|-- config.json
|-- keydown.ogg
`-- keyup.ogg
```

Supported audio formats include `OGG`, `WAV`, and `MP3`.

## Troubleshooting

- No sound:
  - Check mute toggle (`Ctrl+Alt+M`)
  - Verify selected soundpack
  - Check system output device and volume
- Hotkey not working:
  - Run the app with appropriate permissions
  - Check conflicts with other global hotkeys
- Soundpack import issues:
  - Validate `config.json`
  - Ensure referenced audio files exist and are valid

## License

MIT