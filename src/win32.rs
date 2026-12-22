//! Minimal, zero-dependency Win32 FFI bindings for BanglaKey.

#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::ffi::c_void;
use std::ptr::{null, null_mut};

pub type HWND = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HICON = *mut c_void;
pub type HMENU = *mut c_void;
pub type HHOOK = *mut c_void;
pub type HDC = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HFONT = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HKL = *mut c_void;
pub type HANDLE = *mut c_void;
pub type HKEY = *mut c_void;
pub type HMONITOR = *mut c_void;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type ATOM = u16;
pub type BOOL = i32;

pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;

// Window & Hook constants
pub const WH_KEYBOARD_LL: i32 = 13;
pub const WH_MOUSE_LL: i32 = 14;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_KEYUP: u32 = 0x0101;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_RBUTTONDOWN: u32 = 0x0204;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const MONITOR_DEFAULTTONEAREST: u32 = 2;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_APP: u32 = 0x8000;

pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_EX_TOPMOST: u32 = 0x0000_0008;
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub const WS_EX_LAYERED: u32 = 0x0008_0000;
pub const WS_EX_NOACTIVATE: u32 = 0x0800_0000;

pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNOACTIVATE: i32 = 4;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const SWP_SHOWWINDOW: u32 = 0x0040;
pub const HWND_TOPMOST: HWND = -1isize as HWND;

pub const LWA_ALPHA: u32 = 0x0000_0002;

// Virtual Keys
pub const VK_BACK: u32 = 0x08;
pub const VK_TAB: u32 = 0x09;
pub const VK_RETURN: u32 = 0x0D;
pub const VK_SHIFT: i32 = 0x10;
pub const VK_CONTROL: i32 = 0x11;
pub const VK_MENU: i32 = 0x12; // Alt
pub const VK_ESCAPE: u32 = 0x1B;
pub const VK_SPACE: u32 = 0x20;
pub const VK_PRIOR: u32 = 0x21;
pub const VK_NEXT: u32 = 0x22;
pub const VK_END: u32 = 0x23;
pub const VK_HOME: u32 = 0x24;
pub const VK_LEFT: u32 = 0x25;
pub const VK_UP: u32 = 0x26;
pub const VK_RIGHT: u32 = 0x27;
pub const VK_DOWN: u32 = 0x28;
pub const VK_DELETE: u32 = 0x2E;
pub const VK_LWIN: i32 = 0x5B;
pub const VK_RWIN: i32 = 0x5C;
pub const VK_F12: u32 = 0x7B;

// SendInput
pub const INPUT_KEYBOARD: u32 = 1;
pub const KEYEVENTF_KEYUP: u32 = 0x0002;
pub const KEYEVENTF_UNICODE: u32 = 0x0004;

// Tray Icon
pub const NIM_ADD: u32 = 0x0000_0000;
pub const NIM_MODIFY: u32 = 0x0000_0001;
pub const NIM_DELETE: u32 = 0x0000_0002;
pub const NIF_MESSAGE: u32 = 0x0000_0001;
pub const NIF_ICON: u32 = 0x0000_0002;
pub const NIF_TIP: u32 = 0x0000_0004;

// Menu
pub const MF_STRING: u32 = 0x0000_0000;
pub const MF_SEPARATOR: u32 = 0x0000_0800;
pub const MF_CHECKED: u32 = 0x0000_0008;
pub const TPM_RIGHTALIGN: u32 = 0x0008;
pub const TPM_BOTTOMALIGN: u32 = 0x0020;

// GDI
pub const SRCCOPY: u32 = 0x00CC_0020;
pub const TRANSPARENT: i32 = 1;
pub const DT_LEFT: u32 = 0x0000;
pub const DT_CENTER: u32 = 0x0001;
pub const DT_VCENTER: u32 = 0x0004;
pub const DT_SINGLELINE: u32 = 0x0020;
pub const FW_NORMAL: i32 = 400;
pub const FW_BOLD: i32 = 700;
pub const FW_SEMIBOLD: i32 = 600;
pub const DEFAULT_CHARSET: u32 = 1;
pub const CLEARTYPE_QUALITY: u32 = 5;
pub const SPI_GETWORKAREA: u32 = 0x0030;

// Registry
pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001u32 as isize as HKEY;
pub const KEY_READ: u32 = 0x20019;
pub const KEY_WRITE: u32 = 0x20006;
pub const REG_SZ: u32 = 1;
pub const ERROR_ALREADY_EXISTS: u32 = 183;

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: u32,
    pub pt: POINT,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: u32,
    pub style: u32,
    pub lpfnWndProc: Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HICON,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
pub struct KBDLLHOOKSTRUCT {
    pub vkCode: u32,
    pub scanCode: u32,
    pub flags: u32,
    pub time: u32,
    pub dwExtraInfo: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KEYBDINPUT {
    pub wVk: u16,
    pub wScan: u16,
    pub dwFlags: u32,
    pub time: u32,
    pub dwExtraInfo: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union INPUT_UNION {
    pub ki: KEYBDINPUT,
    pub _pad: [u8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct INPUT {
    pub r#type: u32,
    pub u: INPUT_UNION,
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: u32,
    pub hWnd: HWND,
    pub uID: u32,
    pub uFlags: u32,
    pub uCallbackMessage: u32,
    pub hIcon: HICON,
    pub szTip: [u16; 128],
    pub dwState: u32,
    pub dwStateMask: u32,
    pub szInfo: [u16; 256],
    pub uVersion: u32,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: u32,
    pub guidItem: [u8; 16],
    pub hBalloonIcon: HICON,
}

#[repr(C)]
pub struct ICONINFO {
    pub fIcon: BOOL,
    pub xHotspot: u32,
    pub yHotspot: u32,
    pub hbmMask: HBITMAP,
    pub hbmColor: HBITMAP,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub fErase: BOOL,
    pub rcPaint: RECT,
    pub fRestore: BOOL,
    pub fIncUpdate: BOOL,
    pub rgbReserved: [u8; 32],
}

#[repr(C)]
pub struct MONITORINFO {
    pub cbSize: u32,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: u32,
}

#[repr(C)]
pub struct GUITHREADINFO {
    pub cbSize: u32,
    pub flags: u32,
    pub hwndActive: HWND,
    pub hwndFocus: HWND,
    pub hwndCapture: HWND,
    pub hwndMenuOwner: HWND,
    pub hwndMoveSize: HWND,
    pub hwndCaret: HWND,
    pub rcCaret: RECT,
}

#[link(name = "user32")]
unsafe extern "system" {
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: u32, wMsgFilterMax: u32) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn DefWindowProcW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn RegisterClassExW(lpWndClass: *const WNDCLASSEXW) -> ATOM;
    pub fn CreateWindowExW(
        dwExStyle: u32,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: u32,
        X: i32,
        Y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *const c_void,
    ) -> HWND;
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn SetWindowPos(
        hWnd: HWND,
        hWndInsertAfter: HWND,
        X: i32,
        Y: i32,
        cx: i32,
        cy: i32,
        uFlags: u32,
    ) -> BOOL;
    pub fn SetLayeredWindowAttributes(hwnd: HWND, crKey: u32, bAlpha: u8, dwFlags: u32) -> BOOL;
    pub fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    pub fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
    pub fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: u32, lpTimerFunc: *const c_void) -> usize;
    pub fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn PostMessageW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn GetForegroundWindow() -> HWND;
    pub fn GetWindowThreadProcessId(hWnd: HWND, lpdwProcessId: *mut u32) -> u32;
    pub fn GetGUIThreadInfo(idThread: u32, pgui: *mut GUITHREADINFO) -> BOOL;
    pub fn ClientToScreen(hWnd: HWND, lpPoint: *mut POINT) -> BOOL;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn SetCapture(hWnd: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
    pub fn MonitorFromWindow(hwnd: HWND, dwFlags: u32) -> HMONITOR;
    pub fn MonitorFromPoint(pt: POINT, dwFlags: u32) -> HMONITOR;
    pub fn GetMonitorInfoW(hMonitor: HMONITOR, lpmi: *mut MONITORINFO) -> BOOL;
    pub fn SystemParametersInfoW(uiAction: u32, uiParam: u32, pvParam: *mut c_void, fWinIni: u32) -> BOOL;

    pub fn SetWindowsHookExW(
        idHook: i32,
        lpfn: Option<unsafe extern "system" fn(i32, WPARAM, LPARAM) -> LRESULT>,
        hmod: HINSTANCE,
        dwThreadId: u32,
    ) -> HHOOK;
    pub fn UnhookWindowsHookEx(hhk: HHOOK) -> BOOL;
    pub fn CallNextHookEx(hhk: HHOOK, nCode: i32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn SendInput(cInputs: u32, pInputs: *const INPUT, cbSize: i32) -> u32;
    pub fn GetAsyncKeyState(vKey: i32) -> i16;
    pub fn GetKeyboardState(lpKeyState: *mut u8) -> BOOL;
    pub fn GetKeyState(nVirtKey: i32) -> i16;
    pub fn ToUnicode(
        wVirtKey: u32,
        wScanCode: u32,
        lpKeyState: *const u8,
        pwszBuff: *mut u16,
        cchBuff: i32,
        wFlags: u32,
    ) -> i32;

    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(hMenu: HMENU, uFlags: u32, uIDNewItem: usize, lpNewItem: *const u16) -> BOOL;
    pub fn TrackPopupMenu(
        hMenu: HMENU,
        uFlags: u32,
        x: i32,
        y: i32,
        nReserved: i32,
        hWnd: HWND,
        prcRect: *const RECT,
    ) -> BOOL;
    pub fn DestroyMenu(hMenu: HMENU) -> BOOL;

    pub fn CreateIconIndirect(piconinfo: *const ICONINFO) -> HICON;
    pub fn DestroyIcon(hIcon: HICON) -> BOOL;
    pub fn DrawTextW(hdc: HDC, lpchText: *const u16, cchText: i32, lprc: *mut RECT, format: u32) -> i32;
    pub fn FillRect(hDC: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    pub fn FrameRect(hDC: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    pub fn GetDC(hWnd: HWND) -> HDC;
    pub fn ReleaseDC(hWnd: HWND, hDC: HDC) -> i32;
}

#[link(name = "shell32")]
unsafe extern "system" {
    pub fn Shell_NotifyIconW(dwMessage: u32, lpData: *const NOTIFYICONDATAW) -> BOOL;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn CreateCompatibleBitmap(hdc: HDC, cx: i32, cy: i32) -> HBITMAP;
    pub fn CreateBitmap(nWidth: i32, nHeight: i32, nPlanes: u32, nBitCount: u32, lpBits: *const c_void) -> HBITMAP;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn CreateSolidBrush(color: u32) -> HBRUSH;
    pub fn CreateRoundRectRgn(x1: i32, y1: i32, x2: i32, y2: i32, w: i32, h: i32) -> HGDIOBJ;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn SetTextColor(hdc: HDC, color: u32) -> u32;
    pub fn RoundRect(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32, width: i32, height: i32) -> BOOL;
    pub fn CreatePen(iStyle: i32, cWidth: i32, color: u32) -> HGDIOBJ;
    pub fn CreateFontW(
        cHeight: i32,
        cWidth: i32,
        cEscapement: i32,
        cOrientation: i32,
        cWeight: i32,
        bItalic: u32,
        bUnderline: u32,
        bStrikeOut: u32,
        iCharSet: u32,
        iOutPrecision: u32,
        iClipPrecision: u32,
        iQuality: u32,
        iPitchAndFamily: u32,
        pszFaceName: *const u16,
    ) -> HFONT;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> HINSTANCE;
    pub fn CreateMutexW(lpMutexAttributes: *const c_void, bInitialOwner: BOOL, lpName: *const u16) -> HANDLE;
    pub fn GetLastError() -> u32;
    pub fn CloseHandle(hObject: HANDLE) -> BOOL;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    pub fn RegOpenKeyExW(hKey: HKEY, lpSubKey: *const u16, ulOptions: u32, samDesired: u32, phkResult: *mut HKEY) -> i32;
    pub fn RegQueryValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        lpReserved: *const u32,
        lpType: *mut u32,
        lpData: *mut u8,
        lpcbData: *mut u32,
    ) -> i32;
    pub fn RegSetValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        Reserved: u32,
        dwType: u32,
        lpData: *const u8,
        cbData: u32,
    ) -> i32;
    pub fn RegDeleteValueW(hKey: HKEY, lpValueName: *const u16) -> i32;
    pub fn RegCloseKey(hKey: HKEY) -> i32;
}

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

/// Get the visible work area (`rcWork`, excluding taskbar) of the monitor
/// containing `pt` (if provided) or the active foreground window.
pub unsafe fn get_visible_work_area(pt: Option<POINT>) -> RECT {
    unsafe {
        let mon = if let Some(p) = pt {
            MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST)
        } else {
            let fg = GetForegroundWindow();
            if !fg.is_null() {
                MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST)
            } else {
                MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTONEAREST)
            }
        };
        if !mon.is_null() {
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(mon, &mut mi) != 0 {
                return mi.rcWork;
            }
        }
        let mut wa = RECT::default();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut wa as *mut RECT as *mut c_void, 0);
        wa
    }
}

// --- Caret Detection (Win32 + MSAA + UI Automation) ---

#[repr(C)]
#[derive(Clone, Copy)]
struct GUID {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct VARIANT_I4 {
    vt: u16,
    res1: u16,
    res2: u16,
    res3: u16,
    l_val: i32,
    _pad: u32,
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(pvReserved: *const c_void, dwCoInit: u32) -> i32;
    fn CoCreateInstance(
        rclsid: *const GUID,
        pUnkOuter: *const c_void,
        dwClsContext: u32,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> i32;
}

#[link(name = "oleaut32")]
unsafe extern "system" {
    fn SafeArrayGetUBound(psa: *const c_void, nDim: u32, plUbound: *mut i32) -> i32;
    fn SafeArrayAccessData(psa: *const c_void, ppvData: *mut *mut c_void) -> i32;
    fn SafeArrayUnaccessData(psa: *const c_void) -> i32;
    fn SafeArrayDestroy(psa: *const c_void) -> i32;
}

#[link(name = "oleacc")]
unsafe extern "system" {
    fn AccessibleObjectFromWindow(
        hwnd: HWND,
        dwId: u32,
        riid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> i32;
}

const CLSCTX_INPROC_SERVER: u32 = 1;
const COINIT_APARTMENTTHREADED: u32 = 2;
const OBJID_CARET: u32 = 0xFFFF_FFF8;
const UIA_TEXT_PATTERN_ID: i32 = 10014;
const UIA_TEXT_PATTERN2_ID: i32 = 10024;

const CLSID_CUI_AUTOMATION: GUID = GUID {
    data1: 0xff48_dba4,
    data2: 0x60ef,
    data3: 0x4201,
    data4: [0xaa, 0x87, 0x54, 0x10, 0x3e, 0xef, 0x59, 0x4e],
};

const IID_IUI_AUTOMATION: GUID = GUID {
    data1: 0x30cb_e57d,
    data2: 0xd9d0,
    data3: 0x452a,
    data4: [0xab, 0x13, 0x7a, 0xc5, 0xac, 0x48, 0x25, 0xee],
};

const IID_IACCESSIBLE: GUID = GUID {
    data1: 0x6187_36e0,
    data2: 0x3c3d,
    data3: 0x11cf,
    data4: [0x81, 0x0c, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71],
};

#[inline]
unsafe fn vtable_fn<T: Copy>(obj: *mut c_void, idx: usize) -> T {
    unsafe {
        let vt = *(obj as *const *const *const c_void);
        std::mem::transmute_copy(&*vt.add(idx))
    }
}

unsafe fn com_release(obj: *mut c_void) {
    if !obj.is_null() {
        unsafe {
            let rel: unsafe extern "system" fn(*mut c_void) -> u32 = vtable_fn(obj, 2);
            rel(obj);
        }
    }
}

unsafe fn rect_from_text_range(range: *mut c_void) -> Option<RECT> {
    if range.is_null() {
        return None;
    }
    unsafe {
        let get_rects: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
            vtable_fn(range, 10);
        let mut psa: *mut c_void = null_mut();
        if get_rects(range, &mut psa) != 0 || psa.is_null() {
            return None;
        }
        let mut ubound: i32 = -1;
        let mut res: Option<RECT> = None;
        if SafeArrayGetUBound(psa, 1, &mut ubound) == 0 && ubound >= 3 {
            let mut data: *mut c_void = null_mut();
            if SafeArrayAccessData(psa, &mut data) == 0 && !data.is_null() {
                let coords = std::slice::from_raw_parts(data as *const f64, (ubound + 1) as usize);
                let left = coords[0].round() as i32;
                let top = coords[1].round() as i32;
                let width = coords[2].round() as i32;
                let height = coords[3].round() as i32;
                if width >= 0 && height > 0 && (left != 0 || top != 0) {
                    res = Some(RECT {
                        left,
                        top,
                        right: left + width,
                        bottom: top + height,
                    });
                }
                SafeArrayUnaccessData(psa);
            }
        }
        SafeArrayDestroy(psa);
        res
    }
}

unsafe fn get_uia_caret_rect() -> Option<RECT> {
    thread_local! {
        static UIA: std::cell::Cell<*mut c_void> = const { std::cell::Cell::new(std::ptr::null_mut()) };
    }
    unsafe {
        let mut uia = UIA.with(|c| c.get());
        if uia.is_null() {
            CoInitializeEx(null(), COINIT_APARTMENTTHREADED);
            let hr = CoCreateInstance(
                &CLSID_CUI_AUTOMATION,
                null(),
                CLSCTX_INPROC_SERVER,
                &IID_IUI_AUTOMATION,
                &mut uia,
            );
            if hr != 0 || uia.is_null() {
                return None;
            }
            UIA.with(|c| c.set(uia));
        }

        // IUIAutomation::GetFocusedElement (vtable 8)
        let get_focused: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
            vtable_fn(uia, 8);
        let mut elem: *mut c_void = null_mut();
        if get_focused(uia, &mut elem) != 0 || elem.is_null() {
            return None;
        }

        // IUIAutomationElement::GetCurrentPattern (vtable 16)
        let get_pattern: unsafe extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> i32 =
            vtable_fn(elem, 16);

        let mut result: Option<RECT> = None;

        // Try TextPattern2::GetCaretRange (vtable 10)
        let mut pat2: *mut c_void = null_mut();
        if get_pattern(elem, UIA_TEXT_PATTERN2_ID, &mut pat2) == 0 && !pat2.is_null() {
            let get_caret: unsafe extern "system" fn(*mut c_void, *mut BOOL, *mut *mut c_void) -> i32 =
                vtable_fn(pat2, 10);
            let mut is_active: BOOL = 0;
            let mut range: *mut c_void = null_mut();
            if get_caret(pat2, &mut is_active, &mut range) == 0 && !range.is_null() {
                result = rect_from_text_range(range);
                if result.is_none() {
                    // ExpandToEnclosingUnit(Character = 0) (vtable 6)
                    let expand: unsafe extern "system" fn(*mut c_void, i32) -> i32 = vtable_fn(range, 6);
                    if expand(range, 0) == 0 {
                        result = rect_from_text_range(range);
                    }
                }
                com_release(range);
            }
            com_release(pat2);
        }

        // Fallback to TextPattern::GetSelection (vtable 5)
        if result.is_none() {
            let mut pat1: *mut c_void = null_mut();
            if get_pattern(elem, UIA_TEXT_PATTERN_ID, &mut pat1) == 0 && !pat1.is_null() {
                let get_sel: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
                    vtable_fn(pat1, 5);
                let mut arr: *mut c_void = null_mut();
                if get_sel(pat1, &mut arr) == 0 && !arr.is_null() {
                    let get_len: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32 =
                        vtable_fn(arr, 3);
                    let mut len: i32 = 0;
                    if get_len(arr, &mut len) == 0 && len > 0 {
                        let get_el: unsafe extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> i32 =
                            vtable_fn(arr, 4);
                        let mut range: *mut c_void = null_mut();
                        if get_el(arr, 0, &mut range) == 0 && !range.is_null() {
                            result = rect_from_text_range(range);
                            if result.is_none() {
                                let expand: unsafe extern "system" fn(*mut c_void, i32) -> i32 =
                                    vtable_fn(range, 6);
                                if expand(range, 0) == 0 {
                                    result = rect_from_text_range(range);
                                }
                            }
                            com_release(range);
                        }
                    }
                    com_release(arr);
                }
                com_release(pat1);
            }
        }

        com_release(elem);
        result
    }
}

/// Get the screen coordinates of the active text caret across Win32, MSAA,
/// and modern UI Automation apps (Chrome, Edge, VS Code, Win11 Notepad, etc.).
pub unsafe fn get_caret_screen_rect() -> Option<RECT> {
    unsafe {
        let fg = GetForegroundWindow();
        if !fg.is_null() {
            let tid = GetWindowThreadProcessId(fg, std::ptr::null_mut());
            let mut gti: GUITHREADINFO = std::mem::zeroed();
            gti.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
            if GetGUIThreadInfo(tid, &mut gti) != 0 {
                // 1. Classic Win32 Caret
                if !gti.hwndCaret.is_null() {
                    let mut pt = POINT {
                        x: gti.rcCaret.left,
                        y: gti.rcCaret.bottom,
                    };
                    if ClientToScreen(gti.hwndCaret, &mut pt) != 0 {
                        let h = (gti.rcCaret.bottom - gti.rcCaret.top).max(16);
                        return Some(RECT {
                            left: pt.x,
                            top: pt.y - h,
                            right: pt.x + 2,
                            bottom: pt.y,
                        });
                    }
                }

                // 2. MSAA OBJID_CARET
                let target_hwnd = if !gti.hwndFocus.is_null() {
                    gti.hwndFocus
                } else {
                    fg
                };
                let mut acc: *mut c_void = null_mut();
                if AccessibleObjectFromWindow(target_hwnd, OBJID_CARET, &IID_IACCESSIBLE, &mut acc) == 0
                    && !acc.is_null()
                {
                    let acc_loc: unsafe extern "system" fn(
                        *mut c_void,
                        *mut i32,
                        *mut i32,
                        *mut i32,
                        *mut i32,
                        VARIANT_I4,
                    ) -> i32 = vtable_fn(acc, 22);
                    let (mut x, mut y, mut w, mut h) = (0, 0, 0, 0);
                    let var_self = VARIANT_I4 {
                        vt: 3, // VT_I4
                        res1: 0,
                        res2: 0,
                        res3: 0,
                        l_val: 0, // CHILDID_SELF
                        _pad: 0,
                    };
                    let hr = acc_loc(acc, &mut x, &mut y, &mut w, &mut h, var_self);
                    com_release(acc);
                    if hr == 0 && h > 0 && (x != 0 || y != 0) {
                        return Some(RECT {
                            left: x,
                            top: y,
                            right: x + w,
                            bottom: y + h,
                        });
                    }
                }
            }
        }

        // 3. Windows UI Automation (Chrome, Edge, VS Code, Win11 Notepad, etc.)
        get_uia_caret_rect()
    }
}
