<div align="center">

<img src="assets/ungravity-logo.png" alt="Ungravity Logo" width="110" />

# Ungravity

**Run multiple isolated Antigravity IDE & `agy` CLI profiles simultaneously.**  
Switch accounts in one click from your Menu Bar (`⌘⇧M`) or manage everything from a fast Rust CLI.

[![Rust](https://img.shields.io/badge/Rust-Core%20%26%20CLI-orange?logo=rust)](https://www.rust-lang.org/)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8DB?logo=tauri)](https://v2.tauri.app/)
[![Vue 3](https://img.shields.io/badge/Vue-3%20%2B%20Tailwind-4FC08D?logo=vuedotjs)](https://vuejs.org/)
[![Platform](https://img.shields.io/badge/OS-macOS%20%7C%20Linux%20%7C%20Windows-lightgrey)](#install)
[![License: MIT](https://img.shields.io/badge/License-MIT-indigo.svg)](LICENSE)

</div>

---

## Preview

<table>
  <tr>
    <td align="center" width="38%">
      <strong>Menu Bar Popover (<code>⌘⇧M</code>)</strong><br/><br/>
      <img src="assets/screenshot-popover.png" alt="Ungravity Menu Bar Popover" width="320" />
    </td>
    <td align="center" width="62%">
      <strong>Full Dashboard</strong><br/><br/>
      <img src="assets/screenshot-dashboard.png" alt="Ungravity Dashboard" width="560" />
    </td>
  </tr>
</table>

---

## Highlights

- **Menu Bar / Tray-First (`⌘⇧M` / `Ctrl+Shift+M`)** — Instant Raycast-style popover that floats even over macOS Full-Screen Spaces (`NSPanel`), with keyboard navigation (`↑` `↓` `↵`), live RAM/PID status, and 1-click launch or stop.
- **Custom Colored Dock Icons** — Pick any color & emoji per profile; on macOS, each launched Antigravity instance gets a zero-overhead APFS copy-on-write bundle with a tinted Ungravity Dock icon so you never mix up windows.
- **Auth-Only (~2 MB) or Full Profiles** — Share your extensions, `settings.json`, `keybindings.json`, and `snippets` via symlinks while keeping login sessions and macOS Keychains 100% isolated.
- **Isolated `agy` CLI & Terminal** — Run `agy` with each profile's isolated account & keychain while keeping your real `.ssh` and `.gitconfig` accessible.
- **Selective Config Sync** — Sync `settings.json`, `keybindings.json`, `snippets`, `GEMINI.md`, or extensions between profiles with `--dry-run` preview and automatic `.bak` backups.
- **Templates & Diagnostics** — Snapshot configured profiles into reusable templates, and run `ungravity doctor` to verify IDE, `agy` CLI, and symlink health.
- **100% Backwards Compatible** — Reads `~/AntigravityProfiles` (`$UNGRAVITY_HOME` or `$MULTIGRAVITY_HOME`) seamlessly.

---

## Install

### macOS / Linux (CLI)

```bash
curl -fsSL https://raw.githubusercontent.com/Bigyohann/ungravity/main/install.sh | bash
```

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/Bigyohann/ungravity/main/install.ps1 | iex
```

### Build from Source (CLI + Desktop App)

```bash
git clone git@github.com:Bigyohann/ungravity.git
cd ungravity

# Install the `ungravity` CLI
cargo install --path crates/ungravity-cli

# Run or bundle the Menu Bar + Dashboard app
cd crates/ungravity-app
pnpm install
pnpm tauri dev      # Development
pnpm tauri build    # Production .app / installer
```

---

## CLI Cheat Sheet

```bash
# Create profiles
ungravity new work --emoji 💼 --color "#6366f1"
ungravity new client-a --auth-only
ungravity new rust-proj --from python-dev

# Launch IDE or `agy` CLI
ungravity work                    # Launch Antigravity IDE
ungravity work --new-window .     # Forward args to Antigravity
ungravity cli work                # Run `agy` CLI with isolated profile
ungravity terminal work           # Open a terminal pre-configured for `agy`

# Monitor & control
ungravity status                  # Live status, PID, account & disk usage
ungravity status --json           # Machine-readable JSON output
ungravity stop work               # Stop running processes for a profile

# Sync & templates
ungravity sync work client-a --settings --gemini --dry-run
ungravity sync work client-a --settings --gemini
ungravity template save work base-dev
ungravity template list

# Diagnostics & shell completions
ungravity doctor
ungravity completion zsh
```

---

## Architecture

| Crate | Role | Stack |
|---|---|---|
| [`ungravity-core`](crates/ungravity-core) | Profiles, symlinks, macOS Keychain, APFS Dock icons, process monitor, sync, doctor | Rust, `sysinfo`, `image`, `serde` |
| [`ungravity-cli`](crates/ungravity-cli) | Fast zero-runtime CLI binary (`ungravity`) | Rust, `clap`, `clap_complete` |
| [`ungravity-app`](crates/ungravity-app) | Menu Bar Popover + Dashboard + Global Shortcut + Auto-Updater | Tauri v2, `tauri-nspanel`, Vue 3, TypeScript, Tailwind CSS v4 |

---

<div align="center">
Made for developers juggling multiple Antigravity accounts.
</div>
