# Changelog

## v0.4.0 - 2026-12-10

This release moves to libghostty-vt 1.1.0, tag vt-1.1.0. Your terminal gains Win32 keyboard input and new terminal data values.

### New features

- Updates the library to libghostty-vt 1.1.0, tag vt-1.1.0. Adds Win32 key events through `KeyEventWin32` and the `WIN32_INPUT` option. Adds the `TerminalData` values `MOUSE_SHIFT_CAPTURE` and `MODIFY_OTHER_KEYS_STATE_2`.

## v0.3.1 - 2026-11-28

This release updates the built libghostty-vt library to version 1.0.2, tag vt-1.0.2. It gives you the bug fixes and performance improvements from libghostty-vt 1.0.1 and 1.0.2.

### Fixes

- The crate now builds libghostty-vt 1.0.2, which fixes bugs and improves performance. The Rust API does not change, so your existing code keeps working.

## v0.3.0 - 2026-11-07

This release builds the bindings from libghostty-vt 1.0.0, tag vt-1.0.0, the first release with a stable C ABI. The API changed, and the scrollback limit now defaults to 10,000 bytes, so update your code before you upgrade.

### New features

- Adds the `STYLE_FLAG_*`, `STYLE_UNDERLINE_MASK` and `IMAGE_LAYER_MASK_*` constants. The encoder, formatter, style, cursor and Kitty image APIs change, so update your calls.

## v0.2.0 - 2026-10-27

This release moves the crate to a newer Ghostty version with kitty graphics and search APIs. It needs Zig 0.17 and removes two bindings, so existing code might break.

### New features

- The crate now builds Ghostty 4a4fc01 and requires Zig 0.17. Code that uses `ghostty_terminal_vt_write_until_ground` or `OscCommandType::CONTEXT_SIGNAL` must change to `ghostty_terminal_vt_write_until` and `OscCommandType::HIERARCHICAL_CONTEXT`.

### Other changes

- Prebuilt libghostty-vt archives are available for Ghostty 4a4fc01.
