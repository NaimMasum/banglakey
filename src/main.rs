#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod avro;
mod local_ai;
mod ollama_ai;
mod win32;

use std::cell::RefCell;
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use win32::*;

const BANG_KEY_EXTRA_INFO: usize = 0x424B_4559; // "BKEY"
const WM_APP_TRAY: u32 = WM_APP + 1;
const WM_APP_MODE_CHANGED: u32 = WM_APP + 2;
const WM_APP_SUGGEST_UPDATE: u32 = WM_APP + 3;
const WM_APP_LLM_READY: u32 = WM_APP + 4;
const TRAY_ICON_ID: u32 = 1;
const TIMER_OSD_HIDE: usize = 1;

const CMD_TOGGLE: usize = 1001;
const CMD_OSD: usize = 1002;
const CMD_AUTOSTART: usize = 1003;
const CMD_AUTOCORRECT: usize = 1005;
const CMD_SUGGEST: usize = 1006;
const CMD_OLLAMA: usize = 1007;
const CMD_EXIT: usize = 1004;

static BN_ACTIVE: AtomicBool = AtomicBool::new(true);
static OSD_ENABLED: AtomicBool = AtomicBool::new(true);
static AUTOCORRECT_ENABLED: AtomicBool = AtomicBool::new(true);
static SUGGEST_ENABLED: AtomicBool = AtomicBool::new(true);
static OLLAMA_ENABLED: AtomicBool = AtomicBool::new(true);

static mut MAIN_HWND: HWND = null_mut();
static mut OSD_HWND: HWND = null_mut();
static mut SUGGEST_HWND: HWND = null_mut();
static mut ICON_BN: HICON = null_mut();
static mut ICON_EN: HICON = null_mut();
static mut KB_HOOK: HHOOK = null_mut();
static mut MOUSE_HOOK: HHOOK = null_mut();

const SUGGEST_WIDTH: i32 = 256;
const SUGGEST_HEADER_H: i32 = 24;
const SUGGEST_ROW_H: i32 = 30;
const SUGGEST_PAD: i32 = 6;

struct CompositionState {
    buffer: String,
    prev_bn: String,
    last_hwnd: HWND,
    suggestions: Vec<String>,
    selected_idx: usize,
    req_seq: u64,
    ai: local_ai::LocalAi,
    ollama: ollama_ai::OllamaClient,
}

impl CompositionState {
    fn new() -> Self {
        let ollama = ollama_ai::OllamaClient::start(|| unsafe {
            if !MAIN_HWND.is_null() {
                PostMessageW(MAIN_HWND, WM_APP_LLM_READY, 0, 0);
            }
        });
        Self {
            buffer: String::with_capacity(64),
            prev_bn: String::with_capacity(128),
            last_hwnd: null_mut(),
            suggestions: Vec::with_capacity(6),
            selected_idx: 0,
            req_seq: 0,
            ai: local_ai::LocalAi::new(),
            ollama,
        }
    }

    fn clear(&mut self) {
        self.buffer.clear();
        self.prev_bn.clear();
        self.suggestions.clear();
        self.selected_idx = 0;
    }

    fn trigger_ollama(&mut self) {
        if !OLLAMA_ENABLED.load(Ordering::Relaxed) || !SUGGEST_ENABLED.load(Ordering::Relaxed) {
            return;
        }
        if self.buffer.is_empty() && self.ai.prev_context_str().is_empty() {
            return;
        }
        self.req_seq = self.req_seq.wrapping_add(1);
        self.ollama.request(ollama_ai::LlmRequest {
            seq: self.req_seq,
            prev_context: self.ai.prev_context_str(),
            roman_buf: self.buffer.clone(),
            primary_bn: self.prev_bn.clone(),
        });
    }

    fn refresh_suggestions(&mut self) {
        if SUGGEST_ENABLED.load(Ordering::Relaxed) && !self.buffer.is_empty() {
            self.suggestions = self.ai.suggest(&self.buffer, &self.prev_bn, 6);
            self.selected_idx = 0;
            self.trigger_ollama();
        } else {
            self.suggestions.clear();
            self.selected_idx = 0;
        }
    }
}

thread_local! {
    static STATE: RefCell<CompositionState> = RefCell::new(CompositionState::new());
    static PINNED_POS: std::cell::Cell<Option<POINT>> = const { std::cell::Cell::new(None) };
    static DRAGGING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static DRAG_OFFSET: std::cell::Cell<POINT> = const { std::cell::Cell::new(POINT { x: 0, y: 0 }) };
}

fn is_avro_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || matches!(ch, '.' | ':' | '^' | '$' | ',' | '`')
}

fn is_word_breaker(vk: u32) -> bool {
    matches!(
        vk,
        VK_SPACE
            | VK_RETURN
            | VK_TAB
            | VK_ESCAPE
            | VK_LEFT
            | VK_RIGHT
            | VK_UP
            | VK_DOWN
            | VK_HOME
            | VK_END
            | VK_PRIOR
            | VK_NEXT
            | VK_DELETE
    )
}

unsafe fn send_diff(backspaces: usize, utf16_units: &[u16]) {
    if backspaces == 0 && utf16_units.is_empty() {
        return;
    }

    let mut inputs: Vec<INPUT> = Vec::with_capacity((backspaces + utf16_units.len()) * 2);

    for _ in 0..backspaces {
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            u: INPUT_UNION {
                ki: KEYBDINPUT {
                    wVk: VK_BACK as u16,
                    wScan: 0,
                    dwFlags: 0,
                    time: 0,
                    dwExtraInfo: BANG_KEY_EXTRA_INFO,
                },
            },
        });
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            u: INPUT_UNION {
                ki: KEYBDINPUT {
                    wVk: VK_BACK as u16,
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: BANG_KEY_EXTRA_INFO,
                },
            },
        });
    }

    for &unit in utf16_units {
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            u: INPUT_UNION {
                ki: KEYBDINPUT {
                    wVk: 0,
                    wScan: unit,
                    dwFlags: KEYEVENTF_UNICODE,
                    time: 0,
                    dwExtraInfo: BANG_KEY_EXTRA_INFO,
                },
            },
        });
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            u: INPUT_UNION {
                ki: KEYBDINPUT {
                    wVk: 0,
                    wScan: unit,
                    dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: BANG_KEY_EXTRA_INFO,
                },
            },
        });
    }

    unsafe {
        SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32);
    }
}

unsafe fn hide_suggest_box() {
    unsafe {
        if !SUGGEST_HWND.is_null() {
            ShowWindow(SUGGEST_HWND, SW_HIDE);
        }
    }
}

unsafe fn update_suggest_box(count: usize) {
    unsafe {
        if count == 0 || !SUGGEST_ENABLED.load(Ordering::Relaxed) {
            hide_suggest_box();
            return;
        }
        if !MAIN_HWND.is_null() {
            PostMessageW(MAIN_HWND, WM_APP_SUGGEST_UPDATE, count, 0);
        }
    }
}

fn clamp_to_work_area(x: i32, y: i32, w: i32, h: i32, wa: RECT) -> (i32, i32) {
    let min_x = wa.left + 8;
    let max_x = (wa.right - w - 8).max(min_x);
    let min_y = wa.top + 8;
    let max_y = (wa.bottom - h - 8).max(min_y);
    (x.clamp(min_x, max_x), y.clamp(min_y, max_y))
}

unsafe fn position_and_show_suggest_box(count: usize) {
    unsafe {
        if SUGGEST_HWND.is_null() || count == 0 || !SUGGEST_ENABLED.load(Ordering::Relaxed) {
            hide_suggest_box();
            return;
        }

        let h = SUGGEST_HEADER_H + (count as i32) * SUGGEST_ROW_H + SUGGEST_PAD;
        let mut wa = get_visible_work_area(None);

        let (mut x, mut y) = if let Some(pinned) = PINNED_POS.with(|c| c.get()) {
            wa = get_visible_work_area(Some(pinned));
            (pinned.x, pinned.y)
        } else if let Some(caret) = get_caret_screen_rect() {
            wa = get_visible_work_area(Some(POINT {
                x: caret.left,
                y: caret.top,
            }));
            let cy = if caret.bottom + 6 + h <= wa.bottom - 8 {
                caret.bottom + 6
            } else {
                caret.top - h - 6
            };
            (caret.left, cy)
        } else {
            (
                wa.left + (wa.right - wa.left - SUGGEST_WIDTH) / 2,
                wa.bottom - h - 76,
            )
        };

        (x, y) = clamp_to_work_area(x, y, SUGGEST_WIDTH, h, wa);

        let rgn = CreateRoundRectRgn(0, 0, SUGGEST_WIDTH, h, 14, 14);
        SetWindowRgn(SUGGEST_HWND, rgn, TRUE);
        SetWindowPos(
            SUGGEST_HWND,
            HWND_TOPMOST,
            x,
            y,
            SUGGEST_WIDTH,
            h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        ShowWindow(SUGGEST_HWND, SW_SHOWNOACTIVATE);
        InvalidateRect(SUGGEST_HWND, null(), TRUE);
    }
}

unsafe fn toggle_mode() {
    let prev = BN_ACTIVE.load(Ordering::Relaxed);
    BN_ACTIVE.store(!prev, Ordering::Relaxed);
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.clear();
        st.ai.reset_context();
    });
    unsafe {
        hide_suggest_box();
        if !MAIN_HWND.is_null() {
            PostMessageW(MAIN_HWND, WM_APP_MODE_CHANGED, 0, 0);
        }
    }
}

unsafe extern "system" fn keyboard_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code < 0 {
        return unsafe { CallNextHookEx(KB_HOOK, code, wparam, lparam) };
    }

    let kb = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };

    // Ignore our own injected events
    if kb.dwExtraInfo == BANG_KEY_EXTRA_INFO {
        return unsafe { CallNextHookEx(KB_HOOK, code, wparam, lparam) };
    }

    let msg = wparam as u32;
    let is_keydown = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;

    if !is_keydown {
        return unsafe { CallNextHookEx(KB_HOOK, code, wparam, lparam) };
    }

    let ctrl_down = unsafe { (GetAsyncKeyState(VK_CONTROL) as u16 & 0x8000) != 0 };
    let alt_down = unsafe { (GetAsyncKeyState(VK_MENU) as u16 & 0x8000) != 0 };
    let win_down = unsafe {
        ((GetAsyncKeyState(VK_LWIN) as u16 & 0x8000) != 0)
            || ((GetAsyncKeyState(VK_RWIN) as u16 & 0x8000) != 0)
    };

    // Global Hotkey 1: Ctrl + Space
    if kb.vkCode == VK_SPACE && ctrl_down && !alt_down && !win_down {
        unsafe { toggle_mode() };
        return 1;
    }

    // Global Hotkey 2: F12 (plain)
    if kb.vkCode == VK_F12 && !ctrl_down && !alt_down && !win_down {
        unsafe { toggle_mode() };
        return 1;
    }

    // Pass everything through when in English mode
    if !BN_ACTIVE.load(Ordering::Relaxed) {
        return unsafe { CallNextHookEx(KB_HOOK, code, wparam, lparam) };
    }

    // Reset composition if user switched window or holds shortcut modifiers
    let fg = unsafe { GetForegroundWindow() };
    // Quick-pick suggestion via Alt + 1..6
    if alt_down && !ctrl_down && !win_down && (0x31..=0x36).contains(&kb.vkCode) {
        let idx = (kb.vkCode - 0x31) as usize;
        let next_count = STATE.with(|s| {
            let mut st = s.borrow_mut();
            if idx < st.suggestions.len() {
                let rom = st.buffer.clone();
                let chosen = st.suggestions[idx].clone();
                let top0 = st.suggestions.first().cloned();
                let zero_char = st.buffer.is_empty();
                if zero_char {
                    let with_space = format!("{} ", chosen);
                    let u16s: Vec<u16> = with_space.encode_utf16().collect();
                    unsafe { send_diff(0, &u16s) };
                } else {
                    let (bs, add) = avro::minimal_utf16_diff(&st.prev_bn, &chosen);
                    unsafe { send_diff(bs, &add) };
                }
                st.ai.commit_with_feedback(&rom, &chosen, idx, top0.as_deref());
                st.clear();
                st.last_hwnd = fg;
                if zero_char && SUGGEST_ENABLED.load(Ordering::Relaxed) {
                    st.suggestions = st.ai.predict_next_words(6);
                    return Some(st.suggestions.len());
                }
                return Some(0);
            }
            None
        });
        if let Some(cnt) = next_count {
            unsafe { update_suggest_box(cnt) };
            return 1;
        }
    }

    if ctrl_down || alt_down || win_down {
        STATE.with(|s| {
            let mut st = s.borrow_mut();
            st.clear();
            st.ai.reset_context();
            st.last_hwnd = fg;
        });
        unsafe { hide_suggest_box() };
        return unsafe { CallNextHookEx(KB_HOOK, code, wparam, lparam) };
    }

    // Handle Up / Down / Tab when Suggestion Box has candidates
    if kb.vkCode == VK_DOWN || kb.vkCode == VK_UP {
        let count = STATE.with(|s| {
            let mut st = s.borrow_mut();
            if st.suggestions.len() > 1 {
                if kb.vkCode == VK_DOWN {
                    st.selected_idx = (st.selected_idx + 1) % st.suggestions.len();
                } else {
                    st.selected_idx = if st.selected_idx == 0 {
                        st.suggestions.len() - 1
                    } else {
                        st.selected_idx - 1
                    };
                }
                if !st.buffer.is_empty() {
                    let chosen = st.suggestions[st.selected_idx].clone();
                    let (bs, add) = avro::minimal_utf16_diff(&st.prev_bn, &chosen);
                    st.prev_bn = chosen;
                    unsafe { send_diff(bs, &add) };
                }
                st.suggestions.len()
            } else {
                0
            }
        });
        if count > 1 {
            unsafe { update_suggest_box(count) };
            return 1;
        }
    }

    if kb.vkCode == VK_TAB {
        let next_count = STATE.with(|s| {
            let mut st = s.borrow_mut();
            if !st.suggestions.is_empty() {
                let rom = st.buffer.clone();
                let sel = st.selected_idx;
                let top0 = st.suggestions.first().cloned();
                let zero_char = st.buffer.is_empty();
                let word = if zero_char {
                    let chosen = st.suggestions[sel].clone();
                    let with_space = format!("{} ", chosen);
                    let u16s: Vec<u16> = with_space.encode_utf16().collect();
                    unsafe { send_diff(0, &u16s) };
                    chosen
                } else {
                    st.prev_bn.clone()
                };
                st.ai.commit_with_feedback(&rom, &word, sel, top0.as_deref());
                st.clear();
                st.last_hwnd = fg;
                if zero_char && SUGGEST_ENABLED.load(Ordering::Relaxed) {
                    st.suggestions = st.ai.predict_next_words(6);
                    return Some(st.suggestions.len());
                }
                Some(0)
            } else {
                None
            }
        });
        if let Some(cnt) = next_count {
            unsafe { update_suggest_box(cnt) };
            return 1;
        }
    }

    // Handle Backspace
    if kb.vkCode == VK_BACK {
        let (handled, count) = STATE.with(|s| {
            let mut st = s.borrow_mut();
            if st.last_hwnd != fg {
                st.clear();
                st.ai.reset_context();
                st.last_hwnd = fg;
                return (false, 0);
            }
            if st.buffer.pop().is_some() {
                let ac = AUTOCORRECT_ENABLED.load(Ordering::Relaxed);
                let next_bn = avro::convert_with_autocorrect(&st.buffer, ac);
                let (bs, add) = avro::minimal_utf16_diff(&st.prev_bn, &next_bn);
                st.prev_bn = next_bn;
                st.refresh_suggestions();
                unsafe { send_diff(bs, &add) };
                (true, st.suggestions.len())
            } else {
                // Closed-loop signal: user backspaced into the last committed word
                st.ai.record_self_correction();
                (false, 0)
            }
        });
        if handled {
            unsafe { update_suggest_box(count) };
            return 1;
        }
        unsafe { hide_suggest_box() };
        return unsafe { CallNextHookEx(KB_HOOK, code, wparam, lparam) };
    }

    // Word breakers / navigation keys
    if is_word_breaker(kb.vkCode) {
        let next_count = STATE.with(|s| {
            let mut st = s.borrow_mut();
            if (kb.vkCode == VK_SPACE || kb.vkCode == VK_RETURN) && !st.prev_bn.is_empty() {
                let rom = st.buffer.clone();
                let word = st.prev_bn.clone();
                let sel = st.selected_idx;
                let top0 = st.suggestions.first().cloned();
                st.ai.commit_with_feedback(&rom, &word, sel, top0.as_deref());
            } else if kb.vkCode == VK_ESCAPE {
                st.ai.record_self_correction();
            } else if kb.vkCode != VK_SPACE {
                st.ai.reset_context();
            }
            st.clear();
            st.last_hwnd = fg;
            if kb.vkCode == VK_SPACE && SUGGEST_ENABLED.load(Ordering::Relaxed) {
                st.suggestions = st.ai.predict_next_words(6);
                st.trigger_ollama();
                st.suggestions.len()
            } else {
                0
            }
        });
        unsafe { update_suggest_box(next_count) };
        return unsafe { CallNextHookEx(KB_HOOK, code, wparam, lparam) };
    }

    // Translate virtual key to Unicode char using current Shift & CapsLock state
    let mut kb_state = [0u8; 256];
    unsafe {
        if (GetAsyncKeyState(VK_SHIFT) as u16 & 0x8000) != 0 {
            kb_state[VK_SHIFT as usize] = 0x80;
        }
        if (GetKeyState(0x14) & 0x0001) != 0 {
            // VK_CAPITAL
            kb_state[0x14] = 0x01;
        }
    }

    let mut buf = [0u16; 4];
    // Flag 0x04 (Win10+) avoids mutating dead-key state
    let count = unsafe { ToUnicode(kb.vkCode, kb.scanCode, kb_state.as_ptr(), buf.as_mut_ptr(), 4, 4) };
    if count == 1 {
        if let Some(ch) = char::from_u32(buf[0] as u32) {
            if is_avro_char(ch) {
                let count = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    if st.last_hwnd != fg {
                        st.clear();
                        st.ai.reset_context();
                        st.last_hwnd = fg;
                    }
                    st.buffer.push(ch);
                    let ac = AUTOCORRECT_ENABLED.load(Ordering::Relaxed);
                    let next_bn = avro::convert_with_autocorrect(&st.buffer, ac);
                    let (bs, add) = avro::minimal_utf16_diff(&st.prev_bn, &next_bn);
                    st.prev_bn = next_bn;
                    st.refresh_suggestions();
                    unsafe { send_diff(bs, &add) };
                    st.suggestions.len()
                });
                unsafe { update_suggest_box(count) };
                return 1;
            } else if !ch.is_control() {
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    st.clear();
                    st.ai.reset_context();
                    st.last_hwnd = fg;
                });
                unsafe { hide_suggest_box() };
            }
        }
    }

    unsafe { CallNextHookEx(KB_HOOK, code, wparam, lparam) }
}

unsafe extern "system" fn mouse_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let msg = wparam as u32;
        if msg == WM_LBUTTONDOWN || msg == WM_RBUTTONDOWN {
            // Do not clear if user clicked inside the Suggestion Box itself
            let mut pt = POINT::default();
            unsafe { GetCursorPos(&mut pt) };
            let in_suggest = unsafe {
                if !SUGGEST_HWND.is_null() {
                    let mut rc = RECT::default();
                    GetWindowRect(SUGGEST_HWND, &mut rc) != 0
                        && pt.x >= rc.left
                        && pt.x <= rc.right
                        && pt.y >= rc.top
                        && pt.y <= rc.bottom
                } else {
                    false
                }
            };
            if !in_suggest {
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    st.clear();
                    st.ai.reset_context();
                });
                unsafe { hide_suggest_box() };
            }
        }
    }
    unsafe { CallNextHookEx(MOUSE_HOOK, code, wparam, lparam) }
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetWindowRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
}

/// Create a crisp 32x32 badge tray icon with GDI.
unsafe fn create_badge_icon(label: &str, bg_color: u32) -> HICON {
    let size = 32i32;
    unsafe {
        let screen_dc = GetDC(null_mut());
        let mem_dc = CreateCompatibleDC(screen_dc);
        let color_bmp = CreateCompatibleBitmap(screen_dc, size, size);
        let old_bmp = SelectObject(mem_dc, color_bmp);

        // Draw rounded badge background
        let bg_brush = CreateSolidBrush(bg_color);
        let pen = CreatePen(0, 1, bg_color);
        let old_brush = SelectObject(mem_dc, bg_brush);
        let old_pen = SelectObject(mem_dc, pen);
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: size,
            bottom: size,
        };
        let black_brush = CreateSolidBrush(rgb(0, 0, 0));
        FillRect(mem_dc, &rect, black_brush);
        DeleteObject(black_brush);

        RoundRect(mem_dc, 1, 1, size - 1, size - 1, 8, 8);

        // Draw text
        let font_name = to_wide("Segoe UI");
        let font = CreateFontW(
            22,
            0,
            0,
            0,
            FW_BOLD,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            0,
            0,
            CLEARTYPE_QUALITY,
            0,
            font_name.as_ptr(),
        );
        let old_font = SelectObject(mem_dc, font);
        SetBkMode(mem_dc, TRANSPARENT);
        SetTextColor(mem_dc, rgb(255, 255, 255));
        let wide_label = to_wide(label);
        DrawTextW(
            mem_dc,
            wide_label.as_ptr(),
            -1,
            &mut rect,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );

        // Monochrome mask bitmap (all 0s = opaque)
        let mask_bits = [0u8; 32 * 4];
        let mask_bmp = CreateBitmap(size, size, 1, 1, mask_bits.as_ptr() as *const c_void);

        SelectObject(mem_dc, old_font);
        SelectObject(mem_dc, old_brush);
        SelectObject(mem_dc, old_pen);
        SelectObject(mem_dc, old_bmp);

        let icon_info = ICONINFO {
            fIcon: TRUE,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask_bmp,
            hbmColor: color_bmp,
        };
        let icon = CreateIconIndirect(&icon_info);

        DeleteObject(font);
        DeleteObject(bg_brush);
        DeleteObject(pen);
        DeleteObject(color_bmp);
        DeleteObject(mask_bmp);
        DeleteDC(mem_dc);
        ReleaseDC(null_mut(), screen_dc);

        icon
    }
}

unsafe fn update_tray_icon(hwnd: HWND, add: bool) {
    let bn = BN_ACTIVE.load(Ordering::Relaxed);
    let tip_text = if bn {
        "BanglaKey [বাংলা • Avro] — Ctrl+Space to switch"
    } else {
        "BanglaKey [English] — Ctrl+Space to switch"
    };

    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ICON_ID;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = WM_APP_TRAY;
    nid.hIcon = unsafe { if bn { ICON_BN } else { ICON_EN } };

    let tip_wide: Vec<u16> = tip_text.encode_utf16().collect();
    let copy_len = tip_wide.len().min(127);
    nid.szTip[..copy_len].copy_from_slice(&tip_wide[..copy_len]);

    unsafe {
        Shell_NotifyIconW(if add { NIM_ADD } else { NIM_MODIFY }, &nid);
    }
}

unsafe fn remove_tray_icon(hwnd: HWND) {
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ICON_ID;
    unsafe {
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

unsafe fn show_osd_toast() {
    if !OSD_ENABLED.load(Ordering::Relaxed) {
        return;
    }
    unsafe {
        if OSD_HWND.is_null() {
            return;
        }
        let mut wa = RECT::default();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut wa as *mut RECT as *mut c_void, 0);
        let w = 200;
        let h = 44;
        let x = wa.left + (wa.right - wa.left - w) / 2;
        let y = wa.bottom - h - 24;

        SetWindowPos(
            OSD_HWND,
            HWND_TOPMOST,
            x,
            y,
            w,
            h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        ShowWindow(OSD_HWND, SW_SHOWNOACTIVATE);
        InvalidateRect(OSD_HWND, null(), TRUE);
        KillTimer(OSD_HWND, TIMER_OSD_HIDE);
        SetTimer(OSD_HWND, TIMER_OSD_HIDE, 900, null());
    }
}

fn is_autostart_enabled() -> bool {
    let subkey = to_wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let val_name = to_wide("BanglaKey");
    let mut hkey: HKEY = null_mut();
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return false;
        }
        let mut size = 0u32;
        let res = RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            null(),
            null_mut(),
            null_mut(),
            &mut size,
        );
        RegCloseKey(hkey);
        res == 0 && size > 0
    }
}

fn toggle_autostart() {
    let subkey = to_wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let val_name = to_wide("BanglaKey");
    let mut hkey: HKEY = null_mut();
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_WRITE, &mut hkey) != 0 {
            return;
        }
        if is_autostart_enabled() {
            RegDeleteValueW(hkey, val_name.as_ptr());
        } else if let Ok(exe) = std::env::current_exe() {
            let quoted = format!("\"{}\"", exe.display());
            let wide = to_wide(&quoted);
            RegSetValueExW(
                hkey,
                val_name.as_ptr(),
                0,
                REG_SZ,
                wide.as_ptr() as *const u8,
                (wide.len() * 2) as u32,
            );
        }
        RegCloseKey(hkey);
    }
}

unsafe fn show_context_menu(hwnd: HWND) {
    unsafe {
        let menu = CreatePopupMenu();
        let bn = BN_ACTIVE.load(Ordering::Relaxed);
        let ac = AUTOCORRECT_ENABLED.load(Ordering::Relaxed);
        let sg = SUGGEST_ENABLED.load(Ordering::Relaxed);
        let ol = OLLAMA_ENABLED.load(Ordering::Relaxed);
        let osd = OSD_ENABLED.load(Ordering::Relaxed);
        let auto = is_autostart_enabled();

        let toggle_label = if bn {
            "Switch to English  (Ctrl+Space)"
        } else {
            "Switch to বাংলা Avro  (Ctrl+Space)"
        };

        AppendMenuW(menu, MF_STRING, CMD_TOGGLE, to_wide(toggle_label).as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(
            menu,
            MF_STRING | if sg { MF_CHECKED } else { 0 },
            CMD_SUGGEST,
            to_wide("Suggestion Box (Local AI)").as_ptr(),
        );
        AppendMenuW(
            menu,
            MF_STRING | if ol { MF_CHECKED } else { 0 },
            CMD_OLLAMA,
            to_wide("Heavy AI (Ollama GPU LLM)").as_ptr(),
        );
        AppendMenuW(
            menu,
            MF_STRING | if ac { MF_CHECKED } else { 0 },
            CMD_AUTOCORRECT,
            to_wide("Autocorrect").as_ptr(),
        );
        AppendMenuW(
            menu,
            MF_STRING | if osd { MF_CHECKED } else { 0 },
            CMD_OSD,
            to_wide("Show Switch Toast").as_ptr(),
        );
        AppendMenuW(
            menu,
            MF_STRING | if auto { MF_CHECKED } else { 0 },
            CMD_AUTOSTART,
            to_wide("Start with Windows").as_ptr(),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_STRING, CMD_EXIT, to_wide("Exit BanglaKey").as_ptr());

        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        TrackPopupMenu(
            menu,
            TPM_RIGHTALIGN | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            0,
            hwnd,
            null(),
        );
        DestroyMenu(menu);
    }
}

unsafe extern "system" fn main_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_APP_TRAY => {
            let event = lparam as u32;
            if event == WM_LBUTTONUP {
                unsafe { toggle_mode() };
            } else if event == WM_RBUTTONUP {
                unsafe { show_context_menu(hwnd) };
            }
            0
        }
        WM_APP_MODE_CHANGED => {
            unsafe {
                update_tray_icon(hwnd, false);
                show_osd_toast();
            }
            0
        }
        WM_APP_SUGGEST_UPDATE => {
            let count = STATE.with(|s| s.borrow().suggestions.len());
            unsafe { position_and_show_suggest_box(count) };
            0
        }
        WM_APP_LLM_READY => {
            let count = STATE.with(|s| {
                let mut st = s.borrow_mut();
                if let Some(res) = st.ollama.take_if_seq(st.req_seq) {
                    if !res.suggestions.is_empty() && SUGGEST_ENABLED.load(Ordering::Relaxed) {
                        let mut merged = Vec::with_capacity(6);
                        if !st.buffer.is_empty() && !st.prev_bn.is_empty() {
                            merged.push(st.prev_bn.clone());
                        }
                        for w in res.suggestions {
                            if !merged.contains(&w) && merged.len() < 6 {
                                merged.push(w);
                            }
                        }
                        for w in &st.suggestions {
                            if !merged.contains(w) && merged.len() < 6 {
                                merged.push(w.clone());
                            }
                        }
                        st.suggestions = merged;
                    }
                }
                st.suggestions.len()
            });
            unsafe { position_and_show_suggest_box(count) };
            0
        }
        WM_COMMAND => {
            let cmd = wparam & 0xFFFF;
            match cmd {
                CMD_TOGGLE => unsafe { toggle_mode() },
                CMD_SUGGEST => {
                    let cur = SUGGEST_ENABLED.load(Ordering::Relaxed);
                    SUGGEST_ENABLED.store(!cur, Ordering::Relaxed);
                    if cur {
                        unsafe { hide_suggest_box() };
                    }
                }
                CMD_OLLAMA => {
                    let cur = OLLAMA_ENABLED.load(Ordering::Relaxed);
                    OLLAMA_ENABLED.store(!cur, Ordering::Relaxed);
                }
                CMD_AUTOCORRECT => {
                    let cur = AUTOCORRECT_ENABLED.load(Ordering::Relaxed);
                    AUTOCORRECT_ENABLED.store(!cur, Ordering::Relaxed);
                }
                CMD_OSD => {
                    let cur = OSD_ENABLED.load(Ordering::Relaxed);
                    OSD_ENABLED.store(!cur, Ordering::Relaxed);
                }
                CMD_AUTOSTART => toggle_autostart(),
                CMD_EXIT => unsafe {
                    DestroyWindow(hwnd);
                },
                _ => {}
            }
            0
        }
        WM_DESTROY => {
            STATE.with(|s| s.borrow_mut().ai.save());
            unsafe {
                remove_tray_icon(hwnd);
                PostQuitMessage(0);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

unsafe extern "system" fn osd_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_TIMER => {
            if wparam == TIMER_OSD_HIDE {
                unsafe {
                    KillTimer(hwnd, TIMER_OSD_HIDE);
                    ShowWindow(hwnd, SW_HIDE);
                }
            }
            0
        }
        WM_PAINT => unsafe {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let bn = BN_ACTIVE.load(Ordering::Relaxed);
            let bg = if bn { rgb(16, 124, 84) } else { rgb(48, 56, 68) };
            let mut rc = RECT {
                left: 0,
                top: 0,
                right: 200,
                bottom: 44,
            };
            let brush = CreateSolidBrush(bg);
            FillRect(hdc, &rc, brush);
            DeleteObject(brush);

            let font_name = to_wide("Segoe UI");
            let font = CreateFontW(
                20,
                0,
                0,
                0,
                FW_SEMIBOLD,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                0,
                0,
                CLEARTYPE_QUALITY,
                0,
                font_name.as_ptr(),
            );
            let old_font = SelectObject(hdc, font);
            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, rgb(255, 255, 255));
            let text = if bn { "বাংলা  •  Avro" } else { "English  •  EN" };
            let wide = to_wide(text);
            DrawTextW(
                hdc,
                wide.as_ptr(),
                -1,
                &mut rc,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            SelectObject(hdc, old_font);
            DeleteObject(font);
            EndPaint(hwnd, &ps);
            0
        },
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

unsafe extern "system" fn suggest_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            if y < SUGGEST_HEADER_H {
                let mut cur = POINT::default();
                let mut rc = RECT::default();
                unsafe {
                    GetCursorPos(&mut cur);
                    GetWindowRect(hwnd, &mut rc);
                    SetCapture(hwnd);
                }
                DRAG_OFFSET.with(|c| {
                    c.set(POINT {
                        x: cur.x - rc.left,
                        y: cur.y - rc.top,
                    })
                });
                DRAGGING.with(|c| c.set(true));
                return 0;
            }
            if y >= SUGGEST_HEADER_H {
                let idx = ((y - SUGGEST_HEADER_H) / SUGGEST_ROW_H) as usize;
                let picked = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    if idx < st.suggestions.len() {
                        let rom = st.buffer.clone();
                        let chosen = st.suggestions[idx].clone();
                        let top0 = st.suggestions.first().cloned();
                        let zero_char = st.buffer.is_empty();
                        if zero_char {
                            let with_space = format!("{} ", chosen);
                            let u16s: Vec<u16> = with_space.encode_utf16().collect();
                            unsafe { send_diff(0, &u16s) };
                        } else {
                            let (bs, add) = avro::minimal_utf16_diff(&st.prev_bn, &chosen);
                            unsafe { send_diff(bs, &add) };
                        }
                        st.ai.commit_with_feedback(&rom, &chosen, idx, top0.as_deref());
                        st.clear();
                        true
                    } else {
                        false
                    }
                });
                if picked {
                    unsafe { hide_suggest_box() };
                }
            }
            0
        }
        WM_MOUSEMOVE => {
            if DRAGGING.with(|c| c.get()) {
                let mut cur = POINT::default();
                let mut rc = RECT::default();
                unsafe {
                    GetCursorPos(&mut cur);
                    GetWindowRect(hwnd, &mut rc);
                }
                let off = DRAG_OFFSET.with(|c| c.get());
                let w = (rc.right - rc.left).max(SUGGEST_WIDTH);
                let h = (rc.bottom - rc.top).max(SUGGEST_HEADER_H + SUGGEST_ROW_H);
                let wa = unsafe { get_visible_work_area(Some(cur)) };
                let (nx, ny) = clamp_to_work_area(cur.x - off.x, cur.y - off.y, w, h, wa);
                PINNED_POS.with(|c| c.set(Some(POINT { x: nx, y: ny })));
                unsafe {
                    SetWindowPos(hwnd, HWND_TOPMOST, nx, ny, w, h, SWP_NOACTIVATE);
                }
            }
            0
        }
        WM_LBUTTONUP => {
            if DRAGGING.with(|c| c.get()) {
                DRAGGING.with(|c| c.set(false));
                unsafe { ReleaseCapture() };
            }
            0
        }
        WM_LBUTTONDBLCLK => {
            // Double-clicking the header snaps the Suggestion Box back to the text cursor
            PINNED_POS.with(|c| c.set(None));
            let count = STATE.with(|s| s.borrow().suggestions.len());
            unsafe { position_and_show_suggest_box(count) };
            0
        }
        WM_PAINT => unsafe {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);

            let (items, sel, learned, llm_model) = STATE.with(|s| {
                let st = s.borrow();
                (
                    st.suggestions.clone(),
                    st.selected_idx,
                    st.ai.learned_word_count(),
                    st.ollama.model_name(),
                )
            });

            let total_h = SUGGEST_HEADER_H + (items.len() as i32) * SUGGEST_ROW_H + SUGGEST_PAD;
            let bg_rc = RECT {
                left: 0,
                top: 0,
                right: SUGGEST_WIDTH,
                bottom: total_h,
            };
            let bg_brush = CreateSolidBrush(rgb(26, 32, 42));
            FillRect(hdc, &bg_rc, bg_brush);
            DeleteObject(bg_brush);

            let border_brush = CreateSolidBrush(rgb(56, 74, 94));
            FrameRect(hdc, &bg_rc, border_brush);
            DeleteObject(border_brush);

            let font_name = to_wide("Segoe UI");
            let header_font = CreateFontW(
                14,
                0,
                0,
                0,
                FW_SEMIBOLD,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                0,
                0,
                CLEARTYPE_QUALITY,
                0,
                font_name.as_ptr(),
            );
            let old_font = SelectObject(hdc, header_font);
            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, rgb(110, 231, 183));
            let mut hdr_rc = RECT {
                left: 10,
                top: 4,
                right: SUGGEST_WIDTH - 10,
                bottom: SUGGEST_HEADER_H,
            };
            let hdr_label = if let Some(ref m) = llm_model {
                if OLLAMA_ENABLED.load(Ordering::Relaxed) {
                    format!("LLM ({}) • Alt+1..6", m)
                } else if learned > 0 {
                    format!("Neural AI ({} learned) • Drag", learned)
                } else {
                    "Neural AI • Alt+1..6 / Tab".to_string()
                }
            } else if learned > 0 {
                format!("Neural AI ({} learned) • Drag", learned)
            } else {
                "Neural AI • Alt+1..6 / Tab".to_string()
            };
            let hdr_text = to_wide(&hdr_label);
            DrawTextW(hdc, hdr_text.as_ptr(), -1, &mut hdr_rc, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
            SelectObject(hdc, old_font);
            DeleteObject(header_font);

            let row_font = CreateFontW(
                18,
                0,
                0,
                0,
                FW_NORMAL,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                0,
                0,
                CLEARTYPE_QUALITY,
                0,
                font_name.as_ptr(),
            );
            let old_row_font = SelectObject(hdc, row_font);

            for (i, item) in items.iter().enumerate() {
                let top = SUGGEST_HEADER_H + (i as i32) * SUGGEST_ROW_H;
                let mut row_rc = RECT {
                    left: 6,
                    top,
                    right: SUGGEST_WIDTH - 6,
                    bottom: top + SUGGEST_ROW_H - 2,
                };

                if i == sel {
                    let sel_brush = CreateSolidBrush(rgb(16, 124, 84));
                    FillRect(hdc, &row_rc, sel_brush);
                    DeleteObject(sel_brush);
                    SetTextColor(hdc, rgb(255, 255, 255));
                } else {
                    SetTextColor(hdc, rgb(226, 232, 240));
                }

                row_rc.left += 8;
                let line = format!("{}.  {}", i + 1, item);
                let wide = to_wide(&line);
                DrawTextW(hdc, wide.as_ptr(), -1, &mut row_rc, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
            }

            SelectObject(hdc, old_row_font);
            DeleteObject(row_font);
            EndPaint(hwnd, &ps);
            0
        },
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn main() {
    unsafe {
        // Ensure single instance
        let mutex_name = to_wide("Local\\BanglaKey_SingleInstance_Mutex");
        let mutex = CreateMutexW(null(), FALSE, mutex_name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if !mutex.is_null() {
                CloseHandle(mutex);
            }
            return;
        }

        let hinstance = GetModuleHandleW(null());

        ICON_BN = create_badge_icon("অ", rgb(16, 138, 92));
        ICON_EN = create_badge_icon("A", rgb(68, 78, 92));

        // Register main hidden window
        let main_class = to_wide("BanglaKeyMainClass");
        let wc_main = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(main_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: ICON_BN,
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: main_class.as_ptr(),
            hIconSm: ICON_BN,
        };
        RegisterClassExW(&wc_main);

        MAIN_HWND = CreateWindowExW(
            0,
            main_class.as_ptr(),
            to_wide("BanglaKey").as_ptr(),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );

        // Register OSD toast window
        let osd_class = to_wide("BanglaKeyOsdClass");
        let wc_osd = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(osd_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: osd_class.as_ptr(),
            hIconSm: null_mut(),
        };
        RegisterClassExW(&wc_osd);

        OSD_HWND = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_NOACTIVATE,
            osd_class.as_ptr(),
            to_wide("").as_ptr(),
            WS_POPUP,
            0,
            0,
            200,
            44,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );
        SetLayeredWindowAttributes(OSD_HWND, 0, 232, LWA_ALPHA);
        let rgn = CreateRoundRectRgn(0, 0, 200, 44, 16, 16);
        SetWindowRgn(OSD_HWND, rgn, TRUE);

        // Register Suggestion Box window
        let suggest_class = to_wide("BanglaKeySuggestClass");
        let wc_suggest = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(suggest_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: suggest_class.as_ptr(),
            hIconSm: null_mut(),
        };
        RegisterClassExW(&wc_suggest);

        SUGGEST_HWND = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_NOACTIVATE,
            suggest_class.as_ptr(),
            to_wide("").as_ptr(),
            WS_POPUP,
            0,
            0,
            SUGGEST_WIDTH,
            100,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );
        SetLayeredWindowAttributes(SUGGEST_HWND, 0, 242, LWA_ALPHA);

        update_tray_icon(MAIN_HWND, true);
        show_osd_toast();

        KB_HOOK = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook_proc), hinstance, 0);
        MOUSE_HOOK = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook_proc), hinstance, 0);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if !KB_HOOK.is_null() {
            UnhookWindowsHookEx(KB_HOOK);
        }
        if !MOUSE_HOOK.is_null() {
            UnhookWindowsHookEx(MOUSE_HOOK);
        }
        DestroyIcon(ICON_BN);
        DestroyIcon(ICON_EN);
        CloseHandle(mutex);
    }
}

#[link(name = "user32")]
unsafe extern "system" {
    fn SetWindowRgn(hWnd: HWND, hRgn: HGDIOBJ, bRedraw: BOOL) -> i32;
}
