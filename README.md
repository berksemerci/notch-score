<p align="center">
  <img src="assets/icon.png" alt="NotchScore Icon" width="128" />
</p>

<h1 align="center">NotchScore</h1>

<p align="center">
  A modern, minimal <strong>Frosted Glass</strong> live sports score notch app built with <strong>Tauri v2 (Rust) + React + TypeScript + Tailwind CSS + Framer Motion</strong> for <strong>Windows &amp; macOS</strong>.
</p>

---

## Highlights

- **Horizon Wing Compact + Swiss Editorial Drawer**: Flush top-edge (`y = 0`) compact pill that morphs smoothly with Framer Motion spring physics into a minimalist Swiss Editorial Frosted Glass drawer.
- **Adaptive Dark & Light Liquid Glass**: Real CSS `backdrop-filter` frosted glass with slim `5px` Apple sliders for Blur and Opacity.
- **Live Active Events Only (Free & Keyless)**: Football (Süper Lig, UCL, Premier League, LaLiga, Bundesliga, Serie A), NBA, EuroLeague, Formula 1, and ATP/WTA Tennis via live public scoreboards — no accounts, no API keys, no TBD/finished clutter.
- **Favorites & Customization**: Top 10 favorite leagues and top 10 favorite teams/athletes with quick show/hide, full sport/league activation toggles, and team/athlete search in Settings. All preferences are stored locally in your OS AppData / Application Support folder.
- **Built-in GitHub Update Checker & Zero Data Collection**: Check for new releases directly from GitHub (`berksemerci/notch-score`), with zero analytics or tracking.

## Download

Prebuilt binaries for **Windows (x86_64)** and **macOS (Apple Silicon & Intel)** are available on the [Releases](https://github.com/berksemerci/notch-score/releases/latest) page.

## Development

```bash
git clone https://github.com/berksemerci/notch-score.git
cd notch-score
npm install
npm run tauri dev
```

## License & Author

Open-source and free under the [MIT License](LICENSE).  
Developed by [Berk Semerci](https://berksemerci.com/) · 2026 · [Buy Me a Coffee](https://buymeacoffee.com/berksemerci)
