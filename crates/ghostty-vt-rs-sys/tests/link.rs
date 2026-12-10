//! The library links and runs: a terminal is created, written to and freed, and a key event
//! round-trips a Windows key record.

use ghostty_vt_rs_sys as ffi;

#[test]
fn creates_writes_and_frees_a_terminal() {
    let mut terminal: ffi::Terminal = std::ptr::null_mut();
    let result = unsafe { ffi::ghostty_terminal_new(std::ptr::null(), &mut terminal, 80, 24) };
    assert_eq!(result, ffi::Result::SUCCESS);
    assert!(!terminal.is_null());
    let result = unsafe { ffi::ghostty_terminal_resize(terminal, 100, 30, 8, 16) };
    assert_eq!(result, ffi::Result::SUCCESS);
    unsafe { ffi::ghostty_terminal_free(terminal) };
}

/// GhosttyKeyEventWin32 crosses the boundary by value, so its layout must match the C struct.
#[test]
fn round_trips_a_win32_key_record() {
    let mut event: ffi::KeyEvent = std::ptr::null_mut();
    let result = unsafe { ffi::ghostty_key_event_new(std::ptr::null(), &mut event) };
    assert_eq!(result, ffi::Result::SUCCESS);
    let win32 = ffi::KeyEventWin32 {
        virtual_key: 0x41,
        scan_code: 0x1e,
        extended: true,
        has_unicode_char: true,
        unicode_char: u16::from(b'a'),
    };
    let result = unsafe { ffi::ghostty_key_event_set_win32(event, win32) };
    assert_eq!(result, ffi::Result::SUCCESS);
    let got = unsafe { ffi::ghostty_key_event_get_win32(event) };
    assert_eq!(
        (
            got.virtual_key,
            got.scan_code,
            got.extended,
            got.has_unicode_char,
            got.unicode_char
        ),
        (0x41, 0x1e, true, true, u16::from(b'a'))
    );
    unsafe { ffi::ghostty_key_event_free(event) };
}
