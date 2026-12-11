<p align="center">
  <img src="assets/icon.png" alt="NotchScore Icon" width="128" />
</p>

<h1 align="center">NotchScore</h1>

<p align="center">
  A modern, minimal, open-source <strong>Frosted Glass</strong> sports score notch app built in <strong>100% pure Rust</strong> for <strong>Windows &amp; macOS</strong>.
</p>

---

## Highlights

- **100% Pure Rust**: Built with `eframe` / `egui`, `ureq` (`rustls`), and `tray-icon` — no Electron, no Node.js, no external runtime.
- **Adaptive Frosted Glass Theme**: Smooth animated transitions between **Dark Glass** (Obsidian) and **Light Glass** (Pearl), adjustable glass opacity, curved-glass top specular sheen, and live score-change aura flashes.
- **Dynamic Island Experience**: Damped spring physics smoothly morph the compact top-center notch pill into an expanded Glass card on hover or click.
- **Live Active Events Only (Free & Keyless)**:
  - **Football**: Premier League, UEFA Champions League, LaLiga, Bundesliga, Serie A, Süper Lig
  - **Basketball**: NBA, EuroLeague
  - **Formula 1**: Live race/qualifying leaderboard & lap counter
  - **Tennis**: ATP & WTA live sets and games
  - Automatically filters out upcoming (`TBD`) and finished matches so your notch stays focused on live action.
- **Built-in Demo Simulation Mode**: Preview the notch UI, live ticking clocks, and score flash animations anytime — even offline or when no live games are playing.
- **Native System Tray / Menu Bar**: Quick show/hide, Dark/Light Glass toggle, Live/Demo switch, manual refresh, and quit on both Windows and macOS.
- **Persistent Preferences**: Theme, glass opacity, top margin, favorites, and enabled sports are saved locally as JSON.

## Download

Prebuilt binaries for **Windows (x86_64)** and **macOS (Apple Silicon & Intel `.app`)** are available on the [Releases](https://github.com/berksemerci/notch-score/releases/latest) page.

## Build & Run

### Prerequisites
- [Rust](https://rustup.rs/) (stable toolchain)

### Windows & macOS
```bash
git clone https://github.com/berksemerci/notch-score.git
cd notch-score
cargo run --release
```

### Run Tests
```bash
cargo test
```

## Architecture

```text
assets/
├── icon.png           # Custom 1024x1024 Frosted Glass app icon & logo
└── icon_64.png        # Embedded 64x64 PNG icon for window & system tray
src/
├── main.rs            # Transparent, frameless, always-on-top launcher (Windows & macOS)
├── app.rs             # Dynamic Island state machine, spring physics & viewport positioning
├── config.rs          # Persistent JSON settings
├── platform.rs        # Win32 (Windows) & CoreGraphics Retina (macOS) monitor width detection
├── tray.rs            # Native system tray / macOS menu bar with custom icon
├── sports/
│   ├── model.rs       # Unified sport, league, and match models
│   ├── espn.rs        # Free, keyless ESPN live scoreboard client (active events only)
│   ├── demo.rs        # Live clock & score simulation (Demo Mode)
│   └── poller.rs      # Non-blocking background polling worker
└── ui/
    ├── spring.rs      # Damped harmonic spring animation engine
    ├── theme.rs       # Adaptive Dark/Light Frosted Glass palette & layered glass renderer
    ├── notch.rs       # Compact Dynamic Island pill view
    └── drawer.rs      # Expanded Glass card, sport filters, match list & settings
```

## License

Open-source and free under the [MIT License](LICENSE).
