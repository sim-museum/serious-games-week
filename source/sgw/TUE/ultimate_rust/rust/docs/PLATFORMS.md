# Platform builds (VB-14)

**Handheld (Linux).** The same binary: `vancouver-ultimate --fullscreen` (alias `--handheld`), or `[display] fullscreen=true`
in the settings file; F11 toggles at run time. The Godot Handheld preset only differed by the `handheld` feature (full
screen at start, 2D layer scaled to 1600 x 900 on a smaller screen). Here the HUD canvas and the menu screens scale by
`min(w/1600, h/900)` below the design size. Offscreen check: `VU_SHOT_SIZE=1280x800` (or `1024x600`) with `VU_SHOT`.

**Windows.** `tools/package_windows.sh <dir>` (target `x86_64-pc-windows-gnu`, mingw-w64 linker in `.cargo/config.toml`).
Settings: `%APPDATA%\vancouver-ultimate\settings.cfg`; the Godot file imported from
`%APPDATA%\Godot\app_userdata\Vancouver Ultimate\settings.cfg`. Under Wine force Vulkan: `WGPU_BACKEND=vulkan` (the DX12
path fails in vkd3d); on real Windows wgpu picks DX12 or Vulkan itself.

**macOS (not built, no Apple SDK or account here).** Would need: targets `aarch64-apple-darwin` and `x86_64-apple-darwin`
(universal via `lipo`), a macOS SDK (build on a Mac, or osxcross with an SDK taken from Xcode), a `.app` bundle with
`assets/` in `Contents/Resources` (the binary looks beside itself: `Contents/MacOS/assets` or `VU_ASSETS`), bundle id
`game.vancouverultimate`, minimum macOS 11 (arm64) / 10.15 (x86_64) as the Godot preset, ad hoc signing
(`codesign --force --deep -s - Vancouver\ Ultimate.app`), no notarization (right-click, Open, the first time). Bevy on
macOS uses Metal; the `iq_sgwplay` gilrs dependency builds there (IOKit).
