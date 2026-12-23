# Changelog

All notable changes to Rovarch will be documented in this file.

## [0.1.3] - 2026-12-23

### Fixed
- The app menu, tray and About icons follow the branding logo again: the hicolor icons were regenerated, and the desktop entry refresh rewrites a stale icon.

## [0.1.2] - 2026-12-23

### Changed
- Rovarch CORE is now a plain part of this repository: its own README, GitHub workflows and AI policy files are gone, and its AGENTS.md is a normal file.
- The core's build ships inside the same release as the launcher instead of a separate `core-v*` release, and the launcher's update check finds it there.
- The core check runs inside the main Check workflow instead of its own.

## [0.1.1] - 2026-12-23

### Changed
- Refreshed the Rovarch, Rovarch Play and Rovarch Studio logos.
- Core checks no longer run on pushes to main, where a core release build already covers the same commit.

## [0.1.0] - 2026-12-23

Fresh start of the project at `dratiux/Rovarch` under version 0.1.0. The entries
below are kept as history from before the restart.

### Changed
- Rovarch CORE now lives in `core/` in this repository; the separate `rovarch-core` repository is retired.
- Core builds are published as `core-v*` releases here, and the launcher updates the core from them.
- Updated the bundled core to Rosemary 0.6.1, which fixes the Roblox Player crash on Metal presentation (`presentDrawable:afterMinimumDuration:`).
- The runtime is presented as Rovarch CORE across the launcher, and the backend modules are named `core` instead of `rosemary`.
- The core's data directory moved from `~/.local/share/rovarch/rosemary` to `~/.local/share/rovarch/core`; the old one is moved over on the first start.
- The stylesheet no longer relies on named colors that GTK dropped at startup, so the whole theme applies, and the launch window is opaque.
- Floating windows (About, Logs) have no title or separator in their header bar.

### Removed
- VR support (OpenXR), its settings, and the OpenXR host-bridge glue in `vr/`.
- The video memory setting, which Rosemary 0.6.1 no longer reads.

## [0.5.0] - 2026-11-26

### Changed
- Renamed the application ID from `io.github.dratiux.Rovarch` to `io.rovarch.app`.
  Desktop shortcuts, the icon, the place-file MIME package and the default-app
  associations a previous version installed are moved over on the first start;
  existing Roblox sign-in and settings are untouched.

## [0.4.0] - 2026-11-26

### Changed
- Moved `Rovarch` and `rovarch-core` to the `RovarchHQ` organization.
- Bundled Rosemary is now pinned to `RovarchHQ/rovarch-core` `v0.5.0-rovarch.1`.
- VR host-bridge glue links against the `rosemary_host_*` exports of the pinned build.

## [0.3.0] - 2026-11-26

### Changed
- Fixed `Chile` region entry showing an extra blank line by trimming region fields from RoValra API and cache.
- Wired `Test Latency` button in Servers page to actively refresh regions and display measured response latency.
- Removed the telemetry bar (`RUNTIME`, `RENDERER`, `PREFIX`, `SESSION TIME`) from the Rovarch Play page.
- Unified the crimson/red color palette and improved `Play` / `Open` button hover contrast and illumination.
- Decoupled Rovarch branding, `About` window, `README.md`, and legacy migration code from Quadra, linking to `Rovarch CORE` (`dratiux/rovarch-core`).
- Updated Rosemary release checks to follow `dratiux/rovarch-core` `-rovarch.` builds.
- Translated remaining dropdown choices (`Choice::label`) and status strings to Arabic.
- Updated `release.yml` workflow to include commit bodies in automated release notes.

## [0.2.0] - 2026-11-26

### Changed
- Removed `Rovarch Logs` from the sidebar (logs remain accessible from `Show Logs` on the Home page).
- Scoped download and installation progress text to the active client page (`Rovarch Play` or `Rovarch Studio`).
- Changed the Rovarch Studio launch button label from `Play` to `Open`.
- Replaced stretched spin controls with a compact, RTL-friendly numeric stepper for CPU cores, video memory, and VR render scale.
- Unified the crimson/red color palette and hover states across the UI.
- Completed Arabic translations across settings, dialogs, and options.

## [0.1.0-beta] - 2026-11-25

### Added
- Initial public beta release of Rovarch.
- Unified sidebar navigation for Home (`Rovarch Play` / `Rovarch Studio`), Servers, Settings, and About.
- GPU-rendered hero glow behind client icons.
- Live settings search and single-column settings layout.
- Floating Logs and About windows.
- AppImage auto-update support and CI release pipeline.
