//! Windows-only Win32 integration.

use crate::errors::{CANNOT_OPEN_CLIPBOARD, NOT_ENOUGH_MEMORY_FOR_DATA};
use std::ffi::c_void;
use std::collections::HashMap;
use std::ptr::null_mut;
use std::sync::{Mutex, OnceLock};

type Bool = i32;
type Uint = u32;
type Handle = *mut c_void;
type Hwnd = Handle;
type Hglobal = Handle;
type Hdc = Handle;
type Hgdiobj = Handle;
type Hbrush = Handle;
type Hmenu = Handle;
type Hmonitor = Handle;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct MonitorInfo {
    cb_size: Uint,
    monitor: Rect,
    work: Rect,
    flags: Uint,
}

#[repr(C)]
struct ToolInfoW {
    cb_size: Uint,
    flags: Uint,
    hwnd: Hwnd,
    id: usize,
    rect: Rect,
    instance: Handle,
    text: *mut u16,
    lparam: isize,
    reserved: *mut c_void,
}

#[repr(C)]
struct PaintStruct {
    hdc: Hdc,
    erase: Bool,
    paint: Rect,
    restore: Bool,
    inc_update: Bool,
    reserved: [u8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct LogFontW {
    height: i32,
    width: i32,
    escapement: i32,
    orientation: i32,
    weight: i32,
    italic: u8,
    underline: u8,
    strike_out: u8,
    char_set: u8,
    out_precision: u8,
    clip_precision: u8,
    quality: u8,
    pitch_and_family: u8,
    face_name: [u16; 32],
}

impl Default for LogFontW {
    fn default() -> Self {
        Self {
            height: 0,
            width: 0,
            escapement: 0,
            orientation: 0,
            weight: 0,
            italic: 0,
            underline: 0,
            strike_out: 0,
            char_set: 0,
            out_precision: 0,
            clip_precision: 0,
            quality: 0,
            pitch_and_family: 0,
            face_name: [0; 32],
        }
    }
}

type SubclassProc = Option<
    unsafe extern "system" fn(Hwnd, Uint, usize, isize, usize, usize) -> isize,
>;
type EnumWindowsProc = Option<unsafe extern "system" fn(Hwnd, isize) -> Bool>;

const CF_UNICODETEXT: Uint = 13;
const GMEM_MOVEABLE: Uint = 0x0002;
const MB_OK: Uint = 0x0000;
const MB_YESNO: Uint = 0x0004;
const MB_ICONQUESTION: Uint = 0x0020;
const MB_ICONINFORMATION: Uint = 0x0040;
const IDYES: i32 = 6;
const WM_PAINT: Uint = 0x000F;
const WM_SIZE: Uint = 0x0005;
const WM_ERASEBKGND: Uint = 0x0014;
const WM_CONTEXTMENU: Uint = 0x007B;
const WM_ACTIVATE: Uint = 0x0006;
const WM_MOUSEACTIVATE: Uint = 0x0021;
const WA_INACTIVE: usize = 0;
const WA_CLICKACTIVE: usize = 2;
const MA_NOACTIVATE: isize = 3;
const WM_LBUTTONDOWN: Uint = 0x0201;
const WM_RBUTTONDOWN: Uint = 0x0204;
const WM_MBUTTONDOWN: Uint = 0x0207;
const WM_XBUTTONDOWN: Uint = 0x020B;
const WM_NCLBUTTONDOWN: Uint = 0x00A1;
const WM_NCRBUTTONDOWN: Uint = 0x00A4;
const WM_NCMBUTTONDOWN: Uint = 0x00A7;
const WM_NCXBUTTONDOWN: Uint = 0x00AB;
const WM_KEYDOWN: Uint = 0x0100;
const WM_CHAR: Uint = 0x0102;
const WM_TIMER: Uint = 0x0113;
const VK_ESCAPE: usize = 0x1B;
const WM_SETFOCUS: Uint = 0x0007;
const WM_KILLFOCUS: Uint = 0x0008;
const WM_GETFONT: Uint = 0x0031;
const EM_GETSEL: Uint = 0x00B0;
const EM_SETSEL: Uint = 0x00B1;
const WM_CLEAR: Uint = 0x0303;
const EM_POSFROMCHAR: Uint = 0x00D6;
const EM_CHARFROMPOS: Uint = 0x00D7;
const EM_LINEINDEX: Uint = 0x00BB;
const WM_SETICON: Uint = 0x0080;
const WM_NCDESTROY: Uint = 0x0082;
const WM_PRINTCLIENT: Uint = 0x0318;
const WM_NCHITTEST: Uint = 0x0084;
const WS_CLIPSIBLINGS: i32 = 0x0400_0000;
// Purely decorative statics must never claim the mouse.  wxStaticText is
// created with SS_NOTIFY on MSW, so DefSubclassProc answers WM_NCHITTEST
// with HTCLIENT and the control swallows every click inside its rectangle.
// The group box is a full-size rectangle drawn *behind* the radio buttons
// and checkboxes it frames, so that swallows exactly the clicks meant for
// the selectors.  HTTRANSPARENT makes Windows keep searching underneath.
const HTTRANSPARENT: isize = -1;
const BM_GETSTATE: Uint = 0x00F2;
const BM_SETSTATE: Uint = 0x00F3;
const BST_PUSHED: usize = 0x0004;
const ICON_SMALL: usize = 0;
const ICON_BIG: usize = 1;
const LR_DEFAULTCOLOR: Uint = 0x0000;
const COLOR_BTNFACE: i32 = 15;
const COLOR_BTNSHADOW: i32 = 16;
const COLOR_BTNHIGHLIGHT: i32 = 20;
const COLOR_3DDKSHADOW: i32 = 21;
const COLOR_3DLIGHT: i32 = 22;
const COLOR_WINDOW: i32 = 5;
const COLOR_WINDOWTEXT: i32 = 8;
const COLOR_GRAYTEXT: i32 = 17;
const EDGE_ETCHED: Uint = 0x0006;
const EDGE_SUNKEN: Uint = 0x000A;
const BF_LEFT: Uint = 0x0001;
const BF_BOTTOM: Uint = 0x0002;
const BF_RECT: Uint = 0x000F;
const DT_CENTER: Uint = 0x0001;
const DT_RIGHT: Uint = 0x0002;
const DT_VCENTER: Uint = 0x0004;
const DT_SINGLELINE: Uint = 0x0020;
const DT_NOPREFIX: Uint = 0x0800;
const TRANSPARENT: i32 = 1;
const OPAQUE: i32 = 2;
const CLEARTYPE_NATURAL_QUALITY: u8 = 6;
const CLASSIC_BUTTON_SUBCLASS_ID: usize = 0xCA1C_9501;
const CLASSIC_BUTTON_KEY_TIMER_ID: usize = 0xCA1C_9511;
const CLASSIC_BUTTON_KEY_PRESS_MS: Uint = 85;
const CLASSIC_FIELD_SUBCLASS_ID: usize = 0xCA1C_9502;
const SELECT_ALL_SUBCLASS_ID: usize = 0xCA1C_9506;
const CLASSIC_GROUP_SUBCLASS_ID: usize = 0xCA1C_9505;
const CLASSIC_SEPARATOR_SUBCLASS_ID: usize = 0xCA1C_9504;
const CLASSIC_VERTICAL_SEPARATOR_SUBCLASS_ID: usize = 0xCA1C_950A;
const CONTEXT_HELP_SUBCLASS_ID: usize = 0xCA1C_9503;
const CONTEXT_HELP_DISMISS_SUBCLASS_ID: usize = 0xCA1C_9507;
const WINDOW_STATE_SUBCLASS_ID: usize = 0xCA1C_9508;
const COMPANION_ACTIVE_SUBCLASS_ID: usize = 0xCA1C_9509;
const COMPANION_OWNER_SUBCLASS_ID: usize = 0xCA1C_950B;
const CLICK_ACTIVATION_FOCUS_SUBCLASS_ID: usize = 0xCA1C_950C;
const KEYDOWN_TRANSLATION_SUBCLASS_ID: usize = 0xCA1C_950D;
const ID_WHATS_THIS: usize = 0xCA1C;
const MF_STRING: Uint = 0x0000;
const TPM_RIGHTBUTTON: Uint = 0x0002;
const TPM_RETURNCMD: Uint = 0x0100;
const WS_POPUP: Uint = 0x8000_0000;
const WS_EX_TOPMOST: Uint = 0x0000_0008;
const TTS_ALWAYSTIP: Uint = 0x0001;
const TTS_NOPREFIX: Uint = 0x0002;
const TTF_IDISHWND: Uint = 0x0001;
const TTF_TRACK: Uint = 0x0020;
const TTF_ABSOLUTE: Uint = 0x0080;
const TTF_TRANSPARENT: Uint = 0x0100;
const WM_USER: Uint = 0x0400;
const TTM_ADDTOOLW: Uint = WM_USER + 50;
const TTM_TRACKACTIVATE: Uint = WM_USER + 17;
const TTM_TRACKPOSITION: Uint = WM_USER + 18;
const TTM_SETTIPBKCOLOR: Uint = WM_USER + 19;
const TTM_SETTIPTEXTCOLOR: Uint = WM_USER + 20;
const TTM_SETMAXTIPWIDTH: Uint = WM_USER + 24;
const TTM_SETWINDOWTHEME: Uint = 0x2000 + 11;

// TTM_ADDTOOL validates TOOLINFO.cbSize and rejects any value it does not
// recognise, returning FALSE without adding the tool.  lpReserved was only
// added to TOOLINFO in comctl32 version 6.  This executable ships without a
// Common Controls v6 manifest -- that is exactly why ui/windows.rs has to set the
// "msw.no-manifest-check" wxWidgets option -- so it binds against comctl32
// v5, whose accepted TOOLINFO stops after lParam.  Reporting the full
// size_of::<ToolInfoW>() therefore failed the size check, TTM_ADDTOOLW
// returned 0, show_context_tooltip destroyed the tooltip window and
// returned silently, and "What's This?" produced no popup at all.
//
// comctl32 v6 still accepts the pre-v6 size for backward compatibility, so
// reporting the size up to and including lParam is correct on both.
const TTTOOLINFO_V2_SIZE: Uint =
    (std::mem::size_of::<ToolInfoW>() - std::mem::size_of::<*mut c_void>()) as Uint;
const SWP_NOSIZE: Uint = 0x0001;
const SWP_NOMOVE: Uint = 0x0002;
const SWP_NOZORDER: Uint = 0x0004;
const SWP_NOACTIVATE: Uint = 0x0010;
const SWP_FRAMECHANGED: Uint = 0x0020;
const GWL_STYLE: i32 = -16;
const GWLP_HWNDPARENT: i32 = -8;
const MONITOR_DEFAULTTONEAREST: Uint = 0x0000_0002;
const SIZE_RESTORED: usize = 0;
const SIZE_MINIMIZED: usize = 1;
const SIZE_MAXIMIZED: usize = 2;

#[link(name = "user32")]
unsafe extern "system" {
    fn OpenClipboard(hwnd: Hwnd) -> Bool;
    fn CloseClipboard() -> Bool;
    fn EmptyClipboard() -> Bool;
    fn GetClipboardData(format: Uint) -> Handle;
    fn SetClipboardData(format: Uint, memory: Handle) -> Handle;
    fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, kind: Uint) -> i32;
    fn FindWindowExW(parent: Hwnd, child_after: Hwnd, class_name: *const u16, window_name: *const u16) -> Hwnd;
    fn MessageBeep(kind: Uint) -> Bool;
    fn CreateIconFromResourceEx(
        bits: *mut u8,
        size: Uint,
        icon: Bool,
        version: Uint,
        width: i32,
        height: i32,
        flags: Uint,
    ) -> Handle;
    fn SendMessageW(hwnd: Hwnd, message: Uint, wparam: usize, lparam: isize) -> isize;
    fn BeginPaint(hwnd: Hwnd, paint: *mut PaintStruct) -> Hdc;
    fn EndPaint(hwnd: Hwnd, paint: *const PaintStruct) -> Bool;
    fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: Bool) -> Bool;
    fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> Bool;
    fn GetWindowRect(hwnd: Hwnd, rect: *mut Rect) -> Bool;
    fn MonitorFromWindow(hwnd: Hwnd, flags: Uint) -> Hmonitor;
    fn GetMonitorInfoW(monitor: Hmonitor, info: *mut MonitorInfo) -> Bool;
    fn GetDpiForWindow(hwnd: Hwnd) -> Uint;
    fn GetWindowLongW(hwnd: Hwnd, index: i32) -> i32;
    fn SetWindowLongW(hwnd: Hwnd, index: i32, value: i32) -> i32;
    #[cfg(target_pointer_width = "64")]
    fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
    #[cfg(target_pointer_width = "32")]
    #[link_name = "SetWindowLongW"]
    fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
    fn SetWindowPos(
        hwnd: Hwnd,
        insert_after: Hwnd,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        flags: Uint,
    ) -> Bool;
    fn GetWindowTextLengthW(hwnd: Hwnd) -> i32;
    fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, max_count: i32) -> i32;
    fn GetSysColorBrush(index: i32) -> Hbrush;
    fn GetSysColor(index: i32) -> u32;
    fn FillRect(hdc: Hdc, rect: *const Rect, brush: Hbrush) -> i32;
    fn DrawEdge(hdc: Hdc, rect: *mut Rect, edge: Uint, flags: Uint) -> Bool;
    fn DrawTextW(hdc: Hdc, text: *const u16, count: i32, rect: *mut Rect, format: Uint) -> i32;
    fn IsWindowEnabled(hwnd: Hwnd) -> Bool;
    fn SetProcessDpiAwarenessContext(value: isize) -> Bool;
    fn CreatePopupMenu() -> Hmenu;
    fn AppendMenuW(menu: Hmenu, flags: Uint, id: usize, text: *const u16) -> Bool;
    fn TrackPopupMenu(
        menu: Hmenu,
        flags: Uint,
        x: i32,
        y: i32,
        reserved: i32,
        owner: Hwnd,
        rect: *const Rect,
    ) -> i32;
    fn DestroyMenu(menu: Hmenu) -> Bool;
    fn GetCursorPos(point: *mut Point) -> Bool;
    fn GetParent(hwnd: Hwnd) -> Hwnd;
    fn GetForegroundWindow() -> Hwnd;
    fn GetActiveWindow() -> Hwnd;
    fn GetFocus() -> Hwnd;
    fn GetKeyboardState(state: *mut u8) -> Bool;
    fn GetKeyboardLayout(thread: u32) -> Handle;
    fn ToUnicodeEx(key: Uint, scan: Uint, state: *const u8, text: *mut u16, count: i32, flags: Uint, layout: Handle) -> i32;
    fn SetFocus(hwnd: Hwnd) -> Hwnd;
    fn SetForegroundWindow(hwnd: Hwnd) -> Bool;
    fn SetActiveWindow(hwnd: Hwnd) -> Hwnd;
    fn EnumChildWindows(parent: Hwnd, callback: EnumWindowsProc, lparam: isize) -> Bool;
    fn SetTimer(hwnd: Hwnd, id: usize, elapse_ms: Uint, timer_proc: *const c_void) -> usize;
    fn KillTimer(hwnd: Hwnd, id: usize) -> Bool;
    fn IsWindowVisible(hwnd: Hwnd) -> Bool;
    fn CreateWindowExW(
        ex_style: Uint,
        class_name: *const u16,
        window_name: *const u16,
        style: Uint,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu: Hmenu,
        instance: Handle,
        param: *mut c_void,
    ) -> Hwnd;
    fn DestroyWindow(hwnd: Hwnd) -> Bool;
}

#[link(name = "uxtheme")]
unsafe extern "system" {
    fn SetWindowTheme(
        hwnd: Hwnd,
        sub_app_name: *const u16,
        sub_id_list: *const u16,
    ) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn SelectObject(hdc: Hdc, object: Hgdiobj) -> Hgdiobj;
    fn SetBkMode(hdc: Hdc, mode: i32) -> i32;
    fn SetBkColor(hdc: Hdc, colour: u32) -> u32;
    fn SetTextColor(hdc: Hdc, colour: u32) -> u32;
    fn GetObjectW(object: Hgdiobj, bytes: i32, data: *mut c_void) -> i32;
    fn CreateFontIndirectW(log_font: *const LogFontW) -> Hgdiobj;
    fn DeleteObject(object: Hgdiobj) -> Bool;
}

#[link(name = "comctl32")]
unsafe extern "system" {
    fn SetWindowSubclass(
        hwnd: Hwnd,
        proc: SubclassProc,
        id: usize,
        ref_data: usize,
    ) -> Bool;
    fn GetWindowSubclass(hwnd:Hwnd, proc:SubclassProc, id:usize, ref_data:*mut usize)->Bool;
    fn RemoveWindowSubclass(hwnd: Hwnd, proc: SubclassProc, id: usize) -> Bool;
    fn DefSubclassProc(hwnd: Hwnd, message: Uint, wparam: usize, lparam: isize) -> isize;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(module_name: *const u16) -> Handle;
    fn GlobalAlloc(flags: Uint, bytes: usize) -> Hglobal;
    fn GlobalLock(memory: Hglobal) -> *mut c_void;
    fn GlobalUnlock(memory: Hglobal) -> Bool;
    fn GlobalFree(memory: Hglobal) -> Hglobal;
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn colour_ref(red: u8, green: u8, blue: u8) -> u32 {
    red as u32 | ((green as u32) << 8) | ((blue as u32) << 16)
}

#[derive(Default)]
struct ActiveTooltip {
    hwnd: usize,
    text: Option<Box<[u16]>>,
}

#[derive(Debug)]
struct ContextHelpData {
    body: String,
    menu_label: String,
}

fn active_tooltip() -> &'static Mutex<ActiveTooltip> {
    static ACTIVE: OnceLock<Mutex<ActiveTooltip>> = OnceLock::new();
    ACTIVE.get_or_init(|| Mutex::new(ActiveTooltip::default()))
}

/// Track the heap allocation currently supplied to each subclass.  Calling
/// SetWindowSubclass again with the same proc/id updates dwRefData but does
/// not free the old pointer, so language switching needs to retire it here.
fn context_help_bindings() -> &'static Mutex<HashMap<usize, usize>> {
    static BINDINGS: OnceLock<Mutex<HashMap<usize, usize>>> = OnceLock::new();
    BINDINGS.get_or_init(|| Mutex::new(HashMap::new()))
}

unsafe fn dismiss_context_tooltip_impl() {
    let Ok(mut active) = active_tooltip().lock() else {
        return;
    };
    if active.hwnd != 0 {
        let _ = DestroyWindow(active.hwnd as Hwnd);
        active.hwnd = 0;
    }
    // The tooltip window has been destroyed before the backing UTF-16 text is released.
    active.text = None;
}

pub fn dismiss_context_tooltip() {
    unsafe { dismiss_context_tooltip_impl() }
}

fn packed_point(x: i32, y: i32) -> isize {
    let lo = (x as u32) & 0xFFFF;
    let hi = ((y as u32) & 0xFFFF) << 16;
    (lo | hi) as isize
}

unsafe fn show_context_tooltip(source: Hwnd, body: &str) {
    dismiss_context_tooltip_impl();
    if body.trim().is_empty() {
        return;
    }

    // TTF_IDISHWND has a non-obvious contract: TOOLINFO.hwnd is the
    // *containing* window and TOOLINFO.uId is the child HWND being described.
    let parent = GetParent(source);
    let owner = if parent.is_null() { source } else { parent };

    let module = GetModuleHandleW(std::ptr::null());
    let class_name = wide("tooltips_class32");
    let tooltip = CreateWindowExW(
        WS_EX_TOPMOST,
        class_name.as_ptr(),
        std::ptr::null(),
        WS_POPUP | TTS_ALWAYSTIP | TTS_NOPREFIX,
        0,
        0,
        0,
        0,
        owner,
        null_mut(),
        module,
        null_mut(),
    );
    if tooltip.is_null() {
        return;
    }

    const EMPTY_THEME: [u16; 1] = [0];
    let _ = SendMessageW(
        tooltip,
        TTM_SETWINDOWTHEME,
        0,
        EMPTY_THEME.as_ptr() as isize,
    );
    let _ = SendMessageW(
        tooltip,
        TTM_SETTIPBKCOLOR,
        colour_ref(255, 255, 225) as usize,
        0,
    );
    let _ = SendMessageW(
        tooltip,
        TTM_SETTIPTEXTCOLOR,
        colour_ref(0, 0, 0) as usize,
        0,
    );

    let mut text = wide(body).into_boxed_slice();
    let mut tool = ToolInfoW {
        cb_size: TTTOOLINFO_V2_SIZE,
        flags: TTF_IDISHWND | TTF_TRACK | TTF_ABSOLUTE | TTF_TRANSPARENT,
        hwnd: owner,
        id: source as usize,
        rect: Rect::default(),
        instance: module,
        text: text.as_mut_ptr(),
        lparam: 0,
        reserved: null_mut(),
    };

    if SendMessageW(
        tooltip,
        TTM_ADDTOOLW,
        0,
        &mut tool as *mut ToolInfoW as isize,
    ) == 0
    {
        let _ = DestroyWindow(tooltip);
        return;
    }

    let dpi = GetDpiForWindow(source).max(96);
    let max_width = ((420_i64 * dpi as i64 + 48) / 96).clamp(160, 1000) as isize;
    let _ = SendMessageW(tooltip, TTM_SETMAXTIPWIDTH, 0, max_width);
    let mut cursor = Point::default();
    let _ = GetCursorPos(&mut cursor);
    let offset = ((10_i64 * dpi as i64 + 48) / 96).clamp(6, 32) as i32;
    let _ = SendMessageW(
        tooltip,
        TTM_TRACKPOSITION,
        0,
        packed_point(cursor.x + offset, cursor.y + offset),
    );
    let _ = SendMessageW(
        tooltip,
        TTM_TRACKACTIVATE,
        1,
        &mut tool as *mut ToolInfoW as isize,
    );

    if let Ok(mut active) = active_tooltip().lock() {
        active.hwnd = tooltip as usize;
        active.text = Some(text);
    } else {
        let _ = DestroyWindow(tooltip);
    }
}

unsafe fn show_whats_this_menu(source: Hwnd, body: &str, menu_label: &str) {
    dismiss_context_tooltip_impl();
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    let label = wide(menu_label);
    if AppendMenuW(menu, MF_STRING, ID_WHATS_THIS, label.as_ptr()) == 0 {
        let _ = DestroyMenu(menu);
        return;
    }
    let mut cursor = Point::default();
    let _ = GetCursorPos(&mut cursor);
    let command = TrackPopupMenu(
        menu,
        TPM_RIGHTBUTTON | TPM_RETURNCMD,
        cursor.x,
        cursor.y,
        0,
        source,
        std::ptr::null(),
    );
    let _ = DestroyMenu(menu);
    if command as usize == ID_WHATS_THIS {
        show_context_tooltip(source, body);
    }
}

unsafe extern "system" fn context_help_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: usize,
    lparam: isize,
    _id: usize,
    ref_data: usize,
) -> isize {
    match message {
        WM_CONTEXTMENU => {
            if ref_data != 0 {
                let data = &*(ref_data as *const ContextHelpData);
                show_whats_this_menu(hwnd, &data.body, &data.menu_label);
            }
            0
        }
        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN => {
            dismiss_context_tooltip_impl();
            DefSubclassProc(hwnd, message, wparam, lparam)
        }
        WM_KEYDOWN if wparam == VK_ESCAPE => {
            dismiss_context_tooltip_impl();
            DefSubclassProc(hwnd, message, wparam, lparam)
        }
        WM_NCDESTROY => {
            dismiss_context_tooltip_impl();
            let _ = RemoveWindowSubclass(
                hwnd,
                Some(context_help_proc),
                CONTEXT_HELP_SUBCLASS_ID,
            );
            if let Ok(mut bindings) = context_help_bindings().lock() {
                let ptr = bindings.remove(&(hwnd as usize)).unwrap_or(ref_data);
                if ptr != 0 {
                    drop(Box::from_raw(ptr as *mut ContextHelpData));
                }
            } else if ref_data != 0 {
                drop(Box::from_raw(ref_data as *mut ContextHelpData));
            }
            DefSubclassProc(hwnd, message, wparam, lparam)
        }
        _ => DefSubclassProc(hwnd, message, wparam, lparam),
    }
}

/// Install or replace context help for a control.  Reusing this function is
/// how a live language change updates already-created controls safely.
pub fn install_context_help(hwnd: *mut c_void, text: &str, menu_label: &str) {
    if hwnd.is_null() || text.trim().is_empty() {
        return;
    }
    let binding = Box::into_raw(Box::new(ContextHelpData {
        body: text.to_owned(),
        menu_label: menu_label.to_owned(),
    }));
    unsafe {
        if SetWindowSubclass(
            hwnd as Hwnd,
            Some(context_help_proc),
            CONTEXT_HELP_SUBCLASS_ID,
            binding as usize,
        ) == 0
        {
            drop(Box::from_raw(binding));
            return;
        }

        if let Ok(mut bindings) = context_help_bindings().lock() {
            if let Some(old) = bindings.insert(hwnd as usize, binding as usize) {
                if old != binding as usize {
                    drop(Box::from_raw(old as *mut ContextHelpData));
                }
            }
        }
    }
}

unsafe extern "system" fn context_help_dismiss_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: usize,
    lparam: isize,
    _id: usize,
    _ref_data: usize,
) -> isize {
    match message {
        WM_LBUTTONDOWN
        | WM_RBUTTONDOWN
        | WM_MBUTTONDOWN
        | WM_XBUTTONDOWN
        | WM_NCLBUTTONDOWN
        | WM_NCRBUTTONDOWN
        | WM_NCMBUTTONDOWN
        | WM_NCXBUTTONDOWN => {
            dismiss_context_tooltip_impl();
        }
        WM_ACTIVATE if (wparam & 0xFFFF) == WA_INACTIVE => {
            // Clicking another application deactivates the Calculator; the
            // tracking tooltip should disappear just like classic WinHelp UI.
            dismiss_context_tooltip_impl();
        }
        WM_KEYDOWN if wparam == VK_ESCAPE => {
            dismiss_context_tooltip_impl();
        }
        WM_NCDESTROY => {
            let _ = RemoveWindowSubclass(
                hwnd,
                Some(context_help_dismiss_proc),
                CONTEXT_HELP_DISMISS_SUBCLASS_ID,
            );
        }
        _ => {}
    }
    DefSubclassProc(hwnd, message, wparam, lparam)
}

/// Extend tooltip dismissal to empty panel/chrome areas and non-client
/// clicks, rather than only the control that originally opened the popup.
pub fn install_context_help_dismissal(hwnd: *mut c_void) {
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let _ = SetWindowSubclass(
            hwnd as Hwnd,
            Some(context_help_dismiss_proc),
            CONTEXT_HELP_DISMISS_SUBCLASS_ID,
            0,
        );
    }
}

unsafe extern "system" fn click_activation_focus_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: usize,
    lparam: isize,
    _id: usize,
    _ref_data: usize,
) -> isize {
    match message {
        WM_ACTIVATE if (wparam & 0xFFFF) == WA_CLICKACTIVE => {
            // Finish wx/DefWindowProc activation first, then replace any stale
            // focus left behind by an external companion such as the HLP
            // viewer. A subsequent click on an edit control still receives
            // its normal mouse-focus transition, so graph editing and display
            // selection remain intact.
            let result = DefSubclassProc(hwnd, message, wparam, lparam);
            let _ = SetFocus(hwnd);
            result
        }
        WM_NCDESTROY => {
            let _ = RemoveWindowSubclass(
                hwnd,
                Some(click_activation_focus_proc),
                CLICK_ACTIVATION_FOCUS_SUBCLASS_ID,
            );
            DefSubclassProc(hwnd, message, wparam, lparam)
        }
        _ => DefSubclassProc(hwnd, message, wparam, lparam),
    }
}

/// Restore the Calculator frame's keyboard target when the user clicks back
/// from another top-level window. Limiting this to WA_CLICKACTIVE deliberately
/// avoids stealing a child edit control's focus on Alt-Tab activation.
pub fn install_click_activation_focus_recovery(hwnd: *mut c_void) {
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let _ = SetWindowSubclass(
            hwnd as Hwnd,
            Some(click_activation_focus_proc),
            CLICK_ACTIVATION_FOCUS_SUBCLASS_ID,
            0,
        );
    }
}

thread_local! {
    // Scoped to the native message currently being dispatched to wx. Keeping
    // the original VK/scan pair avoids guessing OEM keys from wx key codes.
    static CURRENT_KEYDOWN: std::cell::Cell<Option<(u32, u32)>> = const { std::cell::Cell::new(None) };
}

unsafe extern "system" fn keydown_translation_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: usize,
    lparam: isize,
    _id: usize,
    _ref_data: usize,
) -> isize {
    if message == 0x0087 {
        // WM_GETDLGCODE: receive WM_CHAR as well as WM_KEYDOWN. Otherwise
        // IsDialogMessage can treat the queued character as an unmatched
        // mnemonic and beep before wx can discard it for the handled key.
        // Function and shortcut-editor textboxes do not install this hook.
        let code = DefSubclassProc(hwnd, message, wparam, lparam) | 0x0080;
        // Enter/Escape must also bypass default-button dialog navigation.
        // Keep Tab, arrows, and all other native dialog flags unchanged.
        return if matches!(wparam, 13 | 27) { code | 0x0004 } else { code };
    }
    if message == WM_KEYDOWN {
        return CURRENT_KEYDOWN.with(|current| {
            let previous = current.replace(Some((
                wparam as u32,
                ((lparam as usize >> 16) & 0xff) as u32,
            )));
            let result = DefSubclassProc(hwnd, message, wparam, lparam);
            current.set(previous);
            result
        });
    }
    if message == WM_NCDESTROY {
        let _ = RemoveWindowSubclass(
            hwnd,
            Some(keydown_translation_proc),
            KEYDOWN_TRANSLATION_SUBCLASS_ID,
        );
    }
    DefSubclassProc(hwnd, message, wparam, lparam)
}

pub fn install_keydown_translation(hwnd: *mut c_void) {
    if !hwnd.is_null() {
        unsafe {
            let _ = SetWindowSubclass(
                hwnd as Hwnd,
                Some(keydown_translation_proc),
                KEYDOWN_TRANSLATION_SUBCLASS_ID,
                0,
            );
        }
    }
}

/// Translate the current key without waiting for wxEVT_CHAR, which native
/// buttons may suppress. Flag 4 leaves Windows' dead-key state untouched.
pub fn keydown_character() -> Option<char> {
    let (key, scan) = CURRENT_KEYDOWN.with(|current| current.get())?;
    unsafe {
        let mut state = [0u8; 256];
        if GetKeyboardState(state.as_mut_ptr()) == 0 {
            return None;
        }
        // Ctrl is part of the shortcut chord, not a request for a control
        // character. Alt/AltGr are excluded by the caller.
        for index in [0x11, 0xa2, 0xa3] {
            state[index] = 0;
        }
        let mut text = [0u16; 4];
        let count = ToUnicodeEx(
            key,
            scan,
            state.as_ptr(),
            text.as_mut_ptr(),
            text.len() as i32,
            4,
            GetKeyboardLayout(0),
        );
        if count != 1 {
            return None;
        }
        char::from_u32(text[0] as u32).filter(|ch| !ch.is_control())
    }
}

struct WindowStateBinding {
    callback: Box<dyn Fn(bool)>,
}

unsafe extern "system" fn window_state_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: usize,
    lparam: isize,
    _id: usize,
    ref_data: usize,
) -> isize {
    if message == WM_NCDESTROY {
        let _ = RemoveWindowSubclass(
            hwnd,
            Some(window_state_proc),
            WINDOW_STATE_SUBCLASS_ID,
        );
        if ref_data != 0 {
            drop(Box::from_raw(ref_data as *mut WindowStateBinding));
        }
        return DefSubclassProc(hwnd, message, wparam, lparam);
    }

    // Let wxWidgets process the native state transition first.  In
    // particular, on SIZE_RESTORED the Calculator's final outer rectangle
    // is then available to the companion-window positioning code.
    let result = DefSubclassProc(hwnd, message, wparam, lparam);
    if message == WM_SIZE && ref_data != 0 {
        let binding = &*(ref_data as *const WindowStateBinding);
        match wparam {
            SIZE_MINIMIZED => (binding.callback)(true),
            SIZE_RESTORED | SIZE_MAXIMIZED => (binding.callback)(false),
            _ => {}
        }
    }
    result
}

/// Observe native minimize/restore transitions for a top-level window.
/// The callback receives true while entering the minimized state and false
/// after the window has been restored/maximized.  This is deliberately
/// separate from visibility: owned companion windows retain their logical
/// open/hidden state while Windows temporarily suppresses them with the
/// minimized owner.
pub fn install_window_state_notifier(
    hwnd: *mut c_void,
    callback: Box<dyn Fn(bool)>,
) {
    if hwnd.is_null() {
        return;
    }
    let binding = Box::into_raw(Box::new(WindowStateBinding { callback }));
    unsafe {
        if SetWindowSubclass(
            hwnd as Hwnd,
            Some(window_state_proc),
            WINDOW_STATE_SUBCLASS_ID,
            binding as usize,
        ) == 0
        {
            drop(Box::from_raw(binding));
        }
    }
}

// --- Native selector notification -------------------------------------
//
// Win32 auto radio buttons and checkboxes (BS_AUTORADIOBUTTON /
// BS_AUTOCHECKBOX) update their own check state and then post
// WM_COMMAND/BN_CLICKED to their *parent*.  Watching the parent panel for
// that notification is the authoritative way to learn that a selector was
// operated: it does not depend on how the wx layer chooses to translate or
// route the notification, and it works for mouse clicks, Space and the
// arrow-key navigation Windows performs inside a radio group.
//
// The subclass is installed ahead of the existing window procedure and
// always forwards through DefSubclassProc, so wxWidgets still sees every
// message exactly as before.
const WM_COMMAND: Uint = 0x0111;
const BM_GETCHECK: Uint = 0x00F0;
const BST_CHECKED: isize = 0x0001;
const BN_CLICKED: u16 = 0;
const SELECTOR_NOTIFY_SUBCLASS_ID: usize = 0xCA1C_9506;

struct SelectorBinding {
    // Child HWNDs stored as usize so the table is a plain integer lookup.
    children: Vec<usize>,
    callback: Box<dyn Fn(usize)>,
}

unsafe extern "system" fn selector_notify_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: usize,
    lparam: isize,
    _id: usize,
    ref_data: usize,
) -> isize {
    match message {
        WM_COMMAND if ref_data != 0 && lparam != 0 => {
            let notification = ((wparam >> 16) & 0xFFFF) as u16;
            if notification == BN_CLICKED {
                let binding = &*(ref_data as *const SelectorBinding);
                let child = lparam as usize;
                if let Some(index) = binding.children.iter().position(|h| *h == child) {
                    (binding.callback)(index);
                }
            }
            DefSubclassProc(hwnd, message, wparam, lparam)
        }
        WM_NCDESTROY => {
            let _ = RemoveWindowSubclass(
                hwnd,
                Some(selector_notify_proc),
                SELECTOR_NOTIFY_SUBCLASS_ID,
            );
            if ref_data != 0 {
                drop(Box::from_raw(ref_data as *mut SelectorBinding));
            }
            DefSubclassProc(hwnd, message, wparam, lparam)
        }
        _ => DefSubclassProc(hwnd, message, wparam, lparam),
    }
}

/// Stop this window from painting over siblings that sit above it.
///
/// Windows dispatches WM_PAINT to overlapping children in top-to-bottom
/// z-order, so a *lowered* window paints last.  draw_classic_group_box
/// fills its whole client rectangle with COLOR_BTNFACE before stroking the
/// etched frame, and that fill covers the radio buttons and checkboxes the
/// frame is drawn around -- they only reappear when a click invalidates an
/// individual control and it repaints itself.  WS_CLIPSIBLINGS removes the
/// siblings above this window from its update region, so the frame paints
/// around the selectors instead of over them.
pub fn enable_clip_siblings(hwnd: *mut c_void) {
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let hwnd = hwnd as Hwnd;
        let style = GetWindowLongW(hwnd, GWL_STYLE);
        if style != 0 && (style & WS_CLIPSIBLINGS) == 0 {
            let _ = SetWindowLongW(hwnd, GWL_STYLE, style | WS_CLIPSIBLINGS);
        }
    }
}

/// Watch `parent` for BN_CLICKED from any of `children`, reporting the
/// index within `children` to `callback`.
pub fn install_selector_notifier(
    parent: *mut c_void,
    children: &[*mut c_void],
    callback: Box<dyn Fn(usize)>,
) {
    if parent.is_null() || children.is_empty() {
        return;
    }
    let binding = Box::into_raw(Box::new(SelectorBinding {
        children: children.iter().map(|h| *h as usize).collect(),
        callback,
    }));
    unsafe {
        if SetWindowSubclass(
            parent as Hwnd,
            Some(selector_notify_proc),
            SELECTOR_NOTIFY_SUBCLASS_ID,
            binding as usize,
        ) == 0
        {
            drop(Box::from_raw(binding));
        }
    }
}

/// Read a radio button's or checkbox's real check state from the control
/// itself, rather than inferring it from a cached model value.
pub fn is_button_checked(hwnd: *mut c_void) -> bool {
    if hwnd.is_null() {
        return false;
    }
    unsafe { SendMessageW(hwnd as Hwnd, BM_GETCHECK, 0, 0) == BST_CHECKED }
}

unsafe fn select_cleartype_font(hwnd: Hwnd, hdc: Hdc) -> (Hgdiobj, Hgdiobj) {
    let base_font = SendMessageW(hwnd, WM_GETFONT, 0, 0) as Hgdiobj;
    if base_font.is_null() {
        return (null_mut(), null_mut());
    }

    // wxWidgets gives us the correct face/size/weight. Clone that LOGFONT
    // and request ClearType Natural explicitly for our coloured Win95
    // labels. This prevents the custom classic-edge painter from falling
    // back to the softer default GDI rasterization path.
    let mut logical = LogFontW::default();
    let copied = GetObjectW(
        base_font,
        std::mem::size_of::<LogFontW>() as i32,
        &mut logical as *mut LogFontW as *mut c_void,
    );
    if copied == 0 {
        return (SelectObject(hdc, base_font), null_mut());
    }
    logical.quality = CLEARTYPE_NATURAL_QUALITY;
    let smooth_font = CreateFontIndirectW(&logical);
    if smooth_font.is_null() {
        return (SelectObject(hdc, base_font), null_mut());
    }
    (SelectObject(hdc, smooth_font), smooth_font)
}

unsafe fn draw_control_text(
    hwnd: Hwnd,
    hdc: Hdc,
    rect: Rect,
    text_colour: u32,
    background_colour: u32,
    pressed_offset: i32,
) {
    let len = GetWindowTextLengthW(hwnd).max(0) as usize;
    let mut text = vec![0u16; len + 1];
    let copied = GetWindowTextW(hwnd, text.as_mut_ptr(), text.len() as i32).max(0) as usize;

    let (old_font, smooth_font) = select_cleartype_font(hwnd, hdc);
    let old_mode = SetBkMode(hdc, OPAQUE);
    let old_background = SetBkColor(hdc, background_colour);
    let colour = if IsWindowEnabled(hwnd) != 0 {
        text_colour
    } else {
        GetSysColor(COLOR_GRAYTEXT)
    };
    let old_colour = SetTextColor(hdc, colour);

    let inset = button_metric(hwnd, 3);
    let mut text_rect = Rect {
        left: rect.left + inset,
        top: rect.top + inset,
        right: rect.right - inset,
        bottom: rect.bottom - inset,
    };
    if pressed_offset > 0 {
        text_rect.left += pressed_offset;
        text_rect.top += pressed_offset;
        text_rect.right += pressed_offset;
        text_rect.bottom += pressed_offset;
    }
    DrawTextW(
        hdc,
        text.as_ptr(),
        copied as i32,
        &mut text_rect,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );

    SetTextColor(hdc, old_colour);
    SetBkColor(hdc, old_background);
    SetBkMode(hdc, old_mode);
    if !old_font.is_null() {
        SelectObject(hdc, old_font);
    }
    if !smooth_font.is_null() {
        DeleteObject(smooth_font);
    }
}

#[derive(Clone, Copy)]
enum ClassicButtonColour {
    Face,
    Highlight,
    Light,
    Shadow,
    DarkShadow,
}

fn classic_button_colour_index(colour: ClassicButtonColour) -> i32 {
    match colour {
        // Preserve the active Windows button face.  Only the bevel geometry
        // is custom; the fill itself must not be replaced by a fixed Win95
        // grey on a modern desktop.
        ClassicButtonColour::Face => COLOR_BTNFACE,
        ClassicButtonColour::Highlight => COLOR_BTNHIGHLIGHT,
        ClassicButtonColour::Light => COLOR_3DLIGHT,
        ClassicButtonColour::Shadow => COLOR_BTNSHADOW,
        ClassicButtonColour::DarkShadow => COLOR_3DDKSHADOW,
    }
}

unsafe fn classic_button_colour(colour: ClassicButtonColour) -> u32 {
    GetSysColor(classic_button_colour_index(colour))
}

unsafe fn classic_button_brush(colour: ClassicButtonColour) -> Hbrush {
    GetSysColorBrush(classic_button_colour_index(colour))
}

unsafe fn fill_classic_rect(
    hdc: Hdc,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    colour: ClassicButtonColour,
) {
    if right <= left || bottom <= top {
        return;
    }
    let rect = Rect { left, top, right, bottom };
    FillRect(hdc, &rect, classic_button_brush(colour));
}

unsafe fn button_metric(hwnd: Hwnd, logical: i32) -> i32 {
    let dpi = GetDpiForWindow(hwnd).max(96);
    ((logical as i64 * dpi as i64 + 48) / 96).max(1) as i32
}

unsafe fn draw_raised_button(hwnd: Hwnd, hdc: Hdc, rect: Rect) -> Rect {
    let edge = button_metric(hwnd, 1);

    // Keep the current Windows button-face colour over the entire client.
    // The stronger relief comes solely from two DPI-scaled edge layers.
    fill_classic_rect(
        hdc,
        rect.left,
        rect.top,
        rect.right,
        rect.bottom,
        ClassicButtonColour::Face,
    );

    // Outer bright/dark pair.
    fill_classic_rect(
        hdc,
        rect.left,
        rect.top,
        rect.right - edge,
        rect.top + edge,
        ClassicButtonColour::Highlight,
    );
    fill_classic_rect(
        hdc,
        rect.left,
        rect.top,
        rect.left + edge,
        rect.bottom - edge,
        ClassicButtonColour::Highlight,
    );
    fill_classic_rect(
        hdc,
        rect.right - edge,
        rect.top,
        rect.right,
        rect.bottom,
        ClassicButtonColour::DarkShadow,
    );
    fill_classic_rect(
        hdc,
        rect.left,
        rect.bottom - edge,
        rect.right,
        rect.bottom,
        ClassicButtonColour::DarkShadow,
    );

    // Inner light/shadow pair. At 200% DPI, each logical one-pixel band is
    // two physical pixels, so the complete bevel is four physical pixels
    // thick without changing the face colour or adding a black projection.
    fill_classic_rect(
        hdc,
        rect.left + edge,
        rect.top + edge,
        rect.right - edge * 2,
        rect.top + edge * 2,
        ClassicButtonColour::Light,
    );
    fill_classic_rect(
        hdc,
        rect.left + edge,
        rect.top + edge,
        rect.left + edge * 2,
        rect.bottom - edge * 2,
        ClassicButtonColour::Light,
    );
    fill_classic_rect(
        hdc,
        rect.right - edge * 2,
        rect.top + edge,
        rect.right - edge,
        rect.bottom - edge,
        ClassicButtonColour::Shadow,
    );
    fill_classic_rect(
        hdc,
        rect.left + edge,
        rect.bottom - edge * 2,
        rect.right - edge,
        rect.bottom - edge,
        ClassicButtonColour::Shadow,
    );

    rect
}

unsafe fn draw_pressed_button(hwnd: Hwnd, hdc: Hdc, rect: Rect) -> Rect {
    let edge = button_metric(hwnd, 1);

    fill_classic_rect(
        hdc,
        rect.left,
        rect.top,
        rect.right,
        rect.bottom,
        ClassicButtonColour::Face,
    );

    // Invert the same two DPI-scaled layers for the pressed state.
    fill_classic_rect(
        hdc,
        rect.left,
        rect.top,
        rect.right - edge,
        rect.top + edge,
        ClassicButtonColour::DarkShadow,
    );
    fill_classic_rect(
        hdc,
        rect.left,
        rect.top,
        rect.left + edge,
        rect.bottom - edge,
        ClassicButtonColour::DarkShadow,
    );
    fill_classic_rect(
        hdc,
        rect.left + edge,
        rect.top + edge,
        rect.right - edge * 2,
        rect.top + edge * 2,
        ClassicButtonColour::Shadow,
    );
    fill_classic_rect(
        hdc,
        rect.left + edge,
        rect.top + edge,
        rect.left + edge * 2,
        rect.bottom - edge * 2,
        ClassicButtonColour::Shadow,
    );
    fill_classic_rect(
        hdc,
        rect.right - edge,
        rect.top,
        rect.right,
        rect.bottom,
        ClassicButtonColour::Highlight,
    );
    fill_classic_rect(
        hdc,
        rect.left,
        rect.bottom - edge,
        rect.right,
        rect.bottom,
        ClassicButtonColour::Highlight,
    );
    fill_classic_rect(
        hdc,
        rect.right - edge * 2,
        rect.top + edge,
        rect.right - edge,
        rect.bottom - edge,
        ClassicButtonColour::Light,
    );
    fill_classic_rect(
        hdc,
        rect.left + edge,
        rect.bottom - edge * 2,
        rect.right - edge,
        rect.bottom - edge,
        ClassicButtonColour::Light,
    );

    rect
}

unsafe fn draw_classic_button(hwnd: Hwnd, hdc: Hdc, text_colour: u32) {
    let mut rect = Rect::default();
    if GetClientRect(hwnd, &mut rect) == 0 {
        return;
    }

    let pushed = (SendMessageW(hwnd, BM_GETSTATE, 0, 0) as usize & BST_PUSHED) != 0;
    let text_rect = if pushed {
        draw_pressed_button(hwnd, hdc, rect)
    } else {
        draw_raised_button(hwnd, hdc, rect)
    };
    draw_control_text(
        hwnd,
        hdc,
        text_rect,
        text_colour,
        classic_button_colour(ClassicButtonColour::Face),
        if pushed { button_metric(hwnd, 1) } else { 0 },
    );
}

unsafe fn draw_classic_display(hwnd: Hwnd, hdc: Hdc) {
    let mut rect = Rect::default();
    if GetClientRect(hwnd, &mut rect) == 0 {
        return;
    }

    FillRect(hdc, &rect, GetSysColorBrush(COLOR_WINDOW));
    let mut edge_rect = rect;
    DrawEdge(hdc, &mut edge_rect, EDGE_SUNKEN, BF_RECT);

    let len = GetWindowTextLengthW(hwnd).max(0) as usize;
    let mut text = vec![0u16; len + 1];
    let copied = GetWindowTextW(hwnd, text.as_mut_ptr(), text.len() as i32).max(0) as usize;
    let (old_font, smooth_font) = select_cleartype_font(hwnd, hdc);
    let old_mode = SetBkMode(hdc, TRANSPARENT);
    let colour = if IsWindowEnabled(hwnd) != 0 {
        GetSysColor(COLOR_WINDOWTEXT)
    } else {
        GetSysColor(COLOR_GRAYTEXT)
    };
    let old_colour = SetTextColor(hdc, colour);
    let mut text_rect = Rect {
        left: rect.left + 5,
        top: rect.top + 3,
        right: rect.right - 5,
        bottom: rect.bottom - 3,
    };
    DrawTextW(
        hdc,
        text.as_ptr(),
        copied as i32,
        &mut text_rect,
        DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );
    SetTextColor(hdc, old_colour);
    SetBkMode(hdc, old_mode);
    if !old_font.is_null() {
        SelectObject(hdc, old_font);
    }
    if !smooth_font.is_null() {
        DeleteObject(smooth_font);
    }
}

unsafe fn draw_classic_sunken_field(hwnd: Hwnd, hdc: Hdc) {
    let mut rect = Rect::default();
    if GetClientRect(hwnd, &mut rect) == 0 {
        return;
    }
    FillRect(hdc, &rect, GetSysColorBrush(COLOR_BTNFACE));
    let mut edge_rect = rect;
    DrawEdge(hdc, &mut edge_rect, EDGE_SUNKEN, BF_RECT);
    draw_control_text(
        hwnd,
        hdc,
        rect,
        GetSysColor(COLOR_WINDOWTEXT),
        GetSysColor(COLOR_BTNFACE),
        0,
    );
}

unsafe fn draw_classic_separator(hwnd: Hwnd, hdc: Hdc) {
    let mut rect = Rect::default();
    if GetClientRect(hwnd, &mut rect) == 0 {
        return;
    }

    FillRect(hdc, &rect, GetSysColorBrush(COLOR_BTNFACE));
    // The original Scientific-mode separator is DrawEdge(EDGE_ETCHED,
    // BF_BOTTOM), recovered at CALC.EXE 0x00402804.
    let mut edge_rect = rect;
    DrawEdge(hdc, &mut edge_rect, EDGE_ETCHED, BF_BOTTOM);
}

unsafe extern "system" fn classic_separator_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: usize,
    lparam: isize,
    _id: usize,
    _ref_data: usize,
) -> isize {
    match message {
        WM_PAINT => {
            let mut paint = PaintStruct {
                hdc: null_mut(),
                erase: 0,
                paint: Rect::default(),
                restore: 0,
                inc_update: 0,
                reserved: [0; 32],
            };
            let hdc = BeginPaint(hwnd, &mut paint);
            if !hdc.is_null() {
                draw_classic_separator(hwnd, hdc);
            }
            EndPaint(hwnd, &paint);
            0
        }
        WM_PRINTCLIENT => {
            let hdc = wparam as Hdc;
            if !hdc.is_null() {
                draw_classic_separator(hwnd, hdc);
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_NCHITTEST => HTTRANSPARENT,
        WM_NCDESTROY => {
            RemoveWindowSubclass(hwnd, Some(classic_separator_proc), CLASSIC_SEPARATOR_SUBCLASS_ID);
            DefSubclassProc(hwnd, message, wparam, lparam)
        }
        _ => DefSubclassProc(hwnd, message, wparam, lparam),
    }
}

pub fn apply_classic_theme(hwnd: *mut c_void) {
    let empty = [0u16];
    unsafe {
        let _ = SetWindowTheme(hwnd, empty.as_ptr(), empty.as_ptr());
    }
}

pub fn install_classic_separator_painter(hwnd: *mut c_void) {
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let _ = SetWindowSubclass(
            hwnd,
            Some(classic_separator_proc),
            CLASSIC_SEPARATOR_SUBCLASS_ID,
            0,
        );
    }
}

unsafe fn draw_classic_vertical_separator(hwnd: Hwnd, hdc: Hdc) {
    let mut rect = Rect::default();
    if GetClientRect(hwnd, &mut rect) == 0 {
        return;
    }

    FillRect(hdc, &rect, GetSysColorBrush(COLOR_BTNFACE));
    // History is a true splitter pane, so the native sash remains the drag
    // target. This tiny child draws only the visible Win95-style boundary
    // immediately inside History without adding a gap between the panes.
    let mut edge_rect = rect;
    DrawEdge(hdc, &mut edge_rect, EDGE_ETCHED, BF_LEFT);
}

unsafe extern "system" fn classic_vertical_separator_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: usize,
    lparam: isize,
    _id: usize,
    _ref_data: usize,
) -> isize {
    match message {
        WM_PAINT => {
            let mut paint = PaintStruct {
                hdc: null_mut(),
                erase: 0,
                paint: Rect::default(),
                restore: 0,
                inc_update: 0,
                reserved: [0; 32],
            };
            let hdc = BeginPaint(hwnd, &mut paint);
            if !hdc.is_null() {
                draw_classic_vertical_separator(hwnd, hdc);
            }
            EndPaint(hwnd, &paint);
            0
        }
        WM_PRINTCLIENT => {
            let hdc = wparam as Hdc;
            if !hdc.is_null() {
                draw_classic_vertical_separator(hwnd, hdc);
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_NCHITTEST => HTTRANSPARENT,
        WM_NCDESTROY => {
            RemoveWindowSubclass(
                hwnd,
                Some(classic_vertical_separator_proc),
                CLASSIC_VERTICAL_SEPARATOR_SUBCLASS_ID,
            );
            DefSubclassProc(hwnd, message, wparam, lparam)
        }
        _ => DefSubclassProc(hwnd, message, wparam, lparam),
    }
}

pub fn install_classic_vertical_separator_painter(hwnd: *mut c_void) {
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let _ = SetWindowSubclass(
            hwnd,
            Some(classic_vertical_separator_proc),
            CLASSIC_VERTICAL_SEPARATOR_SUBCLASS_ID,
            0,
        );
    }
}

pub fn install_classic_splitter_painter(_hwnd: *mut c_void) {}

unsafe fn draw_classic_group_box(hwnd: Hwnd, hdc: Hdc) {
    let mut rect = Rect::default();
    if GetClientRect(hwnd, &mut rect) == 0 {
        return;
    }

    FillRect(hdc, &rect, GetSysColorBrush(COLOR_BTNFACE));
    DrawEdge(hdc, &mut rect, EDGE_ETCHED, BF_RECT);
}

unsafe extern "system" fn classic_group_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: usize,
    lparam: isize,
    _id: usize,
    _ref_data: usize,
) -> isize {
    match message {
        WM_PAINT => {
            let mut paint = PaintStruct {
                hdc: null_mut(),
                erase: 0,
                paint: Rect::default(),
                restore: 0,
                inc_update: 0,
                reserved: [0; 32],
            };
            let hdc = BeginPaint(hwnd, &mut paint);
            if !hdc.is_null() {
                draw_classic_group_box(hwnd, hdc);
            }
            EndPaint(hwnd, &paint);
            0
        }
        WM_PRINTCLIENT => {
            let hdc = wparam as Hdc;
            if !hdc.is_null() {
                draw_classic_group_box(hwnd, hdc);
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_NCHITTEST => HTTRANSPARENT,
        WM_NCDESTROY => {
            RemoveWindowSubclass(hwnd, Some(classic_group_proc), CLASSIC_GROUP_SUBCLASS_ID);
            DefSubclassProc(hwnd, message, wparam, lparam)
        }
        _ => DefSubclassProc(hwnd, message, wparam, lparam),
    }
}

pub fn install_classic_group_box_painter(hwnd: *mut c_void) {
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let _ = SetWindowSubclass(
            hwnd,
            Some(classic_group_proc),
            CLASSIC_GROUP_SUBCLASS_ID,
            0,
        );
    }
}

unsafe extern "system" fn classic_button_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: usize,
    lparam: isize,
    _id: usize,
    ref_data: usize,
) -> isize {
    match message {
        WM_PAINT => {
            let mut paint = PaintStruct {
                hdc: null_mut(),
                erase: 0,
                paint: Rect::default(),
                restore: 0,
                inc_update: 0,
                reserved: [0; 32],
            };
            let hdc = BeginPaint(hwnd, &mut paint);
            if !hdc.is_null() {
                draw_classic_button(hwnd, hdc, ref_data as u32);
            }
            EndPaint(hwnd, &paint);
            0
        }
        WM_PRINTCLIENT => {
            let hdc = wparam as Hdc;
            if !hdc.is_null() {
                draw_classic_button(hwnd, hdc, ref_data as u32);
            }
            0
        }
        // Native BUTTON can draw black text synchronously on these messages,
        // bypassing WM_PAINT. Schedule our painter after the native update.
        0x000C | 0x000A | WM_SETFOCUS | WM_KILLFOCUS | BM_SETSTATE => {
            let result = DefSubclassProc(hwnd, message, wparam, lparam);
            InvalidateRect(hwnd, null_mut(), 0);
            result
        }
        WM_ERASEBKGND => 1,
        WM_TIMER if wparam == CLASSIC_BUTTON_KEY_TIMER_ID => {
            let _ = KillTimer(hwnd, CLASSIC_BUTTON_KEY_TIMER_ID);
            let _ = SendMessageW(hwnd, BM_SETSTATE, 0, 0);
            let _ = InvalidateRect(hwnd, null_mut(), 0);
            0
        }
        WM_NCDESTROY => {
            let _ = KillTimer(hwnd, CLASSIC_BUTTON_KEY_TIMER_ID);
            RemoveWindowSubclass(hwnd, Some(classic_button_proc), CLASSIC_BUTTON_SUBCLASS_ID);
            DefSubclassProc(hwnd, message, wparam, lparam)
        }
        _ => DefSubclassProc(hwnd, message, wparam, lparam),
    }
}

pub fn install_classic_button_painter(hwnd: *mut c_void, red: u8, green: u8, blue: u8) {
    if hwnd.is_null() {
        return;
    }
    let colour = colour_ref(red, green, blue) as usize;
    unsafe {
        let mut current=0;
        if GetWindowSubclass(hwnd,Some(classic_button_proc),CLASSIC_BUTTON_SUBCLASS_ID,&mut current)!=0 && current==colour { return; }
        let _ = SetWindowSubclass(
            hwnd,
            Some(classic_button_proc),
            CLASSIC_BUTTON_SUBCLASS_ID,
            colour,
        );
        InvalidateRect(hwnd, null_mut(), 0);
    }
}

/// Briefly depress a classic Calculator button in response to a keyboard
/// accelerator. Re-arming the timer on key repeat keeps the face down while
/// typing rapidly without blocking the UI thread.
pub fn pulse_classic_button(hwnd: *mut c_void) {
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let hwnd = hwnd as Hwnd;
        let _ = KillTimer(hwnd, CLASSIC_BUTTON_KEY_TIMER_ID);
        let _ = SendMessageW(hwnd, BM_SETSTATE, 1, 0);
        let _ = InvalidateRect(hwnd, null_mut(), 0);
        let _ = SetTimer(
            hwnd,
            CLASSIC_BUTTON_KEY_TIMER_ID,
            CLASSIC_BUTTON_KEY_PRESS_MS,
            null_mut(),
        );
    }
}

/// True only when this exact child owns the thread's keyboard focus.
/// Used to avoid stealing focus from the graph expression editor when the
/// Calculator top-level window is reactivated.
pub fn has_keyboard_focus(hwnd: *mut c_void) -> bool {
    !hwnd.is_null() && unsafe { GetFocus() == hwnd as Hwnd }
}

unsafe extern "system" fn select_all_edit_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: usize,
    lparam: isize,
    _id: usize,
    _ref_data: usize,
) -> isize {
    match message {
        WM_CHAR if wparam == 1 => {
            // Native single-line EDIT controls do not consistently implement
            // Ctrl+A themselves. Keep selection entirely inside the edit so a
            // parent calculator/dialog accelerator cannot steal the chord.
            SendMessageW(hwnd, EM_SETSEL, 0, -1);
            return 0;
        }
        WM_CHAR if wparam == 8 => {
            // wx key events may bubble through the shortcut editor dialog before
            // the native EDIT default handler gets Backspace. Delete the native
            // selection ourselves (or the previous UTF-16 character when there
            // is no selection) so ordinary textbox editing is deterministic.
            let mut start = 0u32;
            let mut end = 0u32;
            SendMessageW(
                hwnd,
                EM_GETSEL,
                &mut start as *mut u32 as usize,
                &mut end as *mut u32 as isize,
            );
            if start == end && start > 0 {
                let len = GetWindowTextLengthW(hwnd).max(0) as usize;
                let mut text = vec![0u16; len + 1];
                let copied = GetWindowTextW(hwnd, text.as_mut_ptr(), text.len() as i32).max(0) as usize;
                let caret = (start as usize).min(copied);
                let mut previous = caret.saturating_sub(1);
                if previous > 0
                    && (0xDC00..=0xDFFF).contains(&text[previous])
                    && (0xD800..=0xDBFF).contains(&text[previous - 1])
                {
                    previous -= 1;
                }
                SendMessageW(hwnd, EM_SETSEL, previous, caret as isize);
            }
            SendMessageW(hwnd, WM_CLEAR, 0, 0);
            return 0;
        }
        WM_NCDESTROY => {
            RemoveWindowSubclass(hwnd, Some(select_all_edit_proc), SELECT_ALL_SUBCLASS_ID);
        }
        _ => {}
    }
    DefSubclassProc(hwnd, message, wparam, lparam)
}

/// Give an ordinary native EDIT control explicit Ctrl+A and Backspace editing.
/// This is used by text fields that live inside dialogs whose keyboard events
/// can otherwise be consumed by calculator shortcut processing.
pub fn install_select_all_shortcut(hwnd: *mut c_void) {
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let hwnd = hwnd as Hwnd;
        SetWindowSubclass(
            hwnd,
            Some(select_all_edit_proc),
            SELECT_ALL_SUBCLASS_ID,
            0,
        );

        // wxComboBox owns a native EDIT child.  Shortcut-dialog preset names
        // remain editable after the field becomes a combobox, so install the
        // same Ctrl+A/Backspace handling on that child when one exists.
        let edit_class = wide("Edit");
        let edit = FindWindowExW(hwnd, null_mut(), edit_class.as_ptr(), std::ptr::null());
        if !edit.is_null() {
            SetWindowSubclass(
                edit,
                Some(select_all_edit_proc),
                SELECT_ALL_SUBCLASS_ID,
                0,
            );
        }
    }
}

unsafe extern "system" fn classic_display_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: usize,
    lparam: isize,
    _id: usize,
    _ref_data: usize,
) -> isize {
    match message {
        WM_CHAR if wparam == 1 => {
            // A standard Windows EDIT control does not consistently provide
            // Ctrl+A itself. Handle the generated control character directly
            // so the focused calculator display selects its complete value.
            SendMessageW(hwnd, EM_SETSEL, 0, -1);
            return 0;
        }
        WM_PAINT if unsafe { GetFocus() == hwnd } => {
            // A focused EDIT control must paint itself so Windows can render
            // the caret and selection exactly once.  The old unconditional
            // custom painter left its text underneath the native selection,
            // producing the apparent duplicate label seen after clicking.
            return DefSubclassProc(hwnd, message, wparam, lparam);
        }
        WM_PAINT => {
            let mut paint = PaintStruct {
                hdc: null_mut(),
                erase: 0,
                paint: Rect::default(),
                restore: 0,
                inc_update: 0,
                reserved: [0; 32],
            };
            let hdc = BeginPaint(hwnd, &mut paint);
            if !hdc.is_null() {
                draw_classic_display(hwnd, hdc);
                EndPaint(hwnd, &paint);
                return 0;
            }
        }
        WM_PRINTCLIENT => {
            let hdc = wparam as Hdc;
            if !hdc.is_null() {
                draw_classic_display(hwnd, hdc);
                return 0;
            }
        }
        WM_SETFOCUS | WM_KILLFOCUS => {
            let result = DefSubclassProc(hwnd, message, wparam, lparam);
            // Switch cleanly between the native selectable edit rendering and
            // the unfocused Win95-style display rendering.
            InvalidateRect(hwnd, null_mut(), 1);
            return result;
        }
        WM_NCDESTROY => {
            RemoveWindowSubclass(hwnd, Some(classic_display_proc), CLASSIC_FIELD_SUBCLASS_ID + 1);
        }
        _ => {}
    }
    DefSubclassProc(hwnd, message, wparam, lparam)
}

pub fn install_classic_display_painter(hwnd: *mut c_void) {
    unsafe {
        if hwnd.is_null() {
            return;
        }
        SetWindowSubclass(
            hwnd as Hwnd,
            Some(classic_display_proc),
            CLASSIC_FIELD_SUBCLASS_ID + 1,
            0,
        );
        InvalidateRect(hwnd as Hwnd, null_mut(), 1);
    }
}

unsafe extern "system" fn classic_field_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: usize,
    lparam: isize,
    _id: usize,
    _ref_data: usize,
) -> isize {
    match message {
        WM_PAINT => {
            let mut paint = PaintStruct {
                hdc: null_mut(),
                erase: 0,
                paint: Rect::default(),
                restore: 0,
                inc_update: 0,
                reserved: [0; 32],
            };
            let hdc = BeginPaint(hwnd, &mut paint);
            if !hdc.is_null() {
                draw_classic_sunken_field(hwnd, hdc);
            }
            EndPaint(hwnd, &paint);
            0
        }
        WM_PRINTCLIENT => {
            let hdc = wparam as Hdc;
            if !hdc.is_null() {
                draw_classic_sunken_field(hwnd, hdc);
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_NCDESTROY => {
            RemoveWindowSubclass(hwnd, Some(classic_field_proc), CLASSIC_FIELD_SUBCLASS_ID);
            DefSubclassProc(hwnd, message, wparam, lparam)
        }
        _ => DefSubclassProc(hwnd, message, wparam, lparam),
    }
}

pub fn install_classic_sunken_field_painter(hwnd: *mut c_void) {
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let _ = SetWindowSubclass(
            hwnd,
            Some(classic_field_proc),
            CLASSIC_FIELD_SUBCLASS_ID,
            0,
        );
    }
}

/// Resize the realized Calculator frame and its active panel using native
/// physical pixels. wxWidgets may expose logical sizes through its public
/// API while Windows has already DPI-scaled child HWND positions, so using
/// wx-level `get_size()`/`set_client_size()` can leave the parent at half
/// the required physical width on a 200% desktop.
///
/// `logical_width`/`logical_height` are the already design-scaled 96-DPI
/// client dimensions used by the wxDragon layout. We multiply them by the
/// actual monitor DPI, then grow the top-level HWND by the exact difference
/// between its current outer and client rectangles. A second pass absorbs
/// any menu/non-client rounding after the first resize.
pub fn fit_calculator_surface(
    frame_hwnd: *mut c_void,
    panel_hwnd: *mut c_void,
    logical_width: i32,
    logical_height: i32,
) -> bool {
    if frame_hwnd.is_null()
        || panel_hwnd.is_null()
        || logical_width <= 0
        || logical_height <= 0
    {
        return false;
    }

    unsafe {
        let frame = frame_hwnd as Hwnd;
        let panel = panel_hwnd as Hwnd;
        let dpi = GetDpiForWindow(frame).max(96);
        let desired_width =
            ((logical_width as i64 * dpi as i64 + 48) / 96).clamp(1, i32::MAX as i64) as i32;
        let desired_height =
            ((logical_height as i64 * dpi as i64 + 48) / 96).clamp(1, i32::MAX as i64) as i32;

        let resize_frame_client = |target_width: i32, target_height: i32| -> bool {
            let mut client = Rect::default();
            let mut outer = Rect::default();
            if GetClientRect(frame, &mut client) == 0 || GetWindowRect(frame, &mut outer) == 0 {
                return false;
            }
            let client_width = (client.right - client.left).max(0);
            let client_height = (client.bottom - client.top).max(0);
            let outer_width = (outer.right - outer.left).max(1);
            let outer_height = (outer.bottom - outer.top).max(1);
            let target_outer_width =
                (outer_width + target_width - client_width).max(1);
            let target_outer_height =
                (outer_height + target_height - client_height).max(1);
            SetWindowPos(
                frame,
                null_mut(),
                0,
                0,
                target_outer_width,
                target_outer_height,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            ) != 0
        };

        if !resize_frame_client(desired_width, desired_height) {
            return false;
        }

        // Re-read the client rectangle after WM_NCCALCSIZE/menu metrics
        // have run. If Windows rounded the first request, correct the exact
        // remaining physical-pixel delta once more.
        let mut actual = Rect::default();
        if GetClientRect(frame, &mut actual) == 0 {
            return false;
        }
        let actual_width = actual.right - actual.left;
        let actual_height = actual.bottom - actual.top;
        if actual_width != desired_width || actual_height != desired_height {
            if !resize_frame_client(desired_width, desired_height) {
                return false;
            }
        }

        // The panels have no sizer: make the active native panel occupy the
        // same physical client surface explicitly. This is the part that
        // buildfix6 never did, so its children remained larger than their
        // clipping parent even after the frame-size attempt.
        if SetWindowPos(
            panel,
            null_mut(),
            0,
            0,
            desired_width,
            desired_height,
            SWP_NOZORDER | SWP_NOACTIVATE,
        ) == 0
        {
            return false;
        }

        true
    }
}

/// Center an already-realized top-level window inside the work area of the
/// monitor nearest that window.  This runs after Calculator's DPI-aware
/// client fitting, so centering uses the final native outer rectangle.
pub fn center_window_on_work_area(hwnd: *mut c_void) -> bool {
    center_window_on_work_area_axes(hwnd, false)
}

pub fn recenter_window_horizontally(hwnd: *mut c_void) -> bool {
    center_window_on_work_area_axes(hwnd, true)
}

fn center_window_on_work_area_axes(hwnd: *mut c_void, horizontal_only: bool) -> bool {
    if hwnd.is_null() {
        return false;
    }

    unsafe {
        let hwnd = hwnd as Hwnd;
        let mut outer = Rect::default();
        if GetWindowRect(hwnd, &mut outer) == 0 {
            return false;
        }

        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if monitor.is_null() {
            return false;
        }
        let mut info = MonitorInfo {
            cb_size: std::mem::size_of::<MonitorInfo>() as Uint,
            ..MonitorInfo::default()
        };
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return false;
        }

        let width = (outer.right - outer.left).max(1);
        let height = (outer.bottom - outer.top).max(1);
        let work_width = (info.work.right - info.work.left).max(1);
        let work_height = (info.work.bottom - info.work.top).max(1);
        let x = info.work.left + (work_width - width) / 2;
        let y = if horizontal_only { outer.top } else { info.work.top + (work_height - height) / 2 };

        SetWindowPos(
            hwnd,
            null_mut(),
            x,
            y,
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE,
        ) != 0
    }
}

/// Convert a mouse position in the native multiline Edit control into the
/// UTF-16 character offset used by the rendered History-entry range table.
/// EM_CHARFROMPOS accounts for wrapping/scrolling, while EM_POSFROMCHAR is
/// used to reject clicks in the empty area below the final text line (where
/// EM_CHARFROMPOS otherwise reports the nearest final character).
pub fn history_text_position_from_point(
    text_hwnd: *mut c_void,
    x: i32,
    y: i32,
) -> Option<usize> {
    if text_hwnd.is_null() || x < 0 || y < 0 {
        return None;
    }

    let x_word = x.clamp(0, u16::MAX as i32) as u16 as u32;
    let y_word = y.clamp(0, u16::MAX as i32) as u16 as u32;
    let packed = (x_word | (y_word << 16)) as isize;
    let result = unsafe {
        SendMessageW(text_hwnd as Hwnd, EM_CHARFROMPOS, 0, packed)
    } as usize;
    let char_index = result & 0xFFFF;
    let line_index = (result >> 16) & 0xFFFF;
    if char_index == 0xFFFF || line_index == 0xFFFF {
        return None;
    }

    let line_start = unsafe {
        SendMessageW(text_hwnd as Hwnd, EM_LINEINDEX, line_index, 0)
    };
    if line_start < 0 {
        return None;
    }
    let line_pos = unsafe {
        SendMessageW(text_hwnd as Hwnd, EM_POSFROMCHAR, line_start as usize, 0)
    };
    if line_pos == -1 {
        return None;
    }
    let signed_hi = |value: isize| -> i32 {
        (((value as usize >> 16) & 0xFFFF) as u16 as i16) as i32
    };
    let line_top = signed_hi(line_pos);

    // Every History entry has an expression and result line, so there is a
    // neighbouring visual line from which we can obtain the native line
    // height even for the final entry. Wrapped lines are handled naturally.
    let next_start = unsafe {
        SendMessageW(text_hwnd as Hwnd, EM_LINEINDEX, line_index + 1, 0)
    };
    let neighbour_top = if next_start >= 0 {
        let pos = unsafe {
            SendMessageW(text_hwnd as Hwnd, EM_POSFROMCHAR, next_start as usize, 0)
        };
        if pos == -1 { None } else { Some(signed_hi(pos)) }
    } else if line_index > 0 {
        let prev_start = unsafe {
            SendMessageW(text_hwnd as Hwnd, EM_LINEINDEX, line_index - 1, 0)
        };
        if prev_start < 0 {
            None
        } else {
            let pos = unsafe {
                SendMessageW(text_hwnd as Hwnd, EM_POSFROMCHAR, prev_start as usize, 0)
            };
            if pos == -1 { None } else { Some(signed_hi(pos)) }
        }
    } else {
        None
    };

    if let Some(neighbour_top) = neighbour_top {
        let line_height = (neighbour_top - line_top).abs().max(1);
        if y < line_top || y >= line_top.saturating_add(line_height) {
            return None;
        }
    }

    Some(char_index)
}

/// Center the titled Statistics Box over Calculator using their realized
/// outer HWND rectangles.  The resulting position is clamped to the
/// Calculator monitor's work area so the utility window never opens partly
/// behind the taskbar or off-screen.
pub fn position_statistics_companion(
    owner_hwnd: *mut c_void,
    stats_hwnd: *mut c_void,
) -> bool {
    if owner_hwnd.is_null() || stats_hwnd.is_null() {
        return false;
    }

    unsafe {
        let owner = owner_hwnd as Hwnd;
        let stats = stats_hwnd as Hwnd;
        let mut owner_outer = Rect::default();
        let mut stats_outer = Rect::default();
        if GetWindowRect(owner, &mut owner_outer) == 0
            || GetWindowRect(stats, &mut stats_outer) == 0
        {
            return false;
        }

        let width = (stats_outer.right - stats_outer.left).max(1);
        let height = (stats_outer.bottom - stats_outer.top).max(1);
        let owner_width = (owner_outer.right - owner_outer.left).max(1);
        let owner_height = (owner_outer.bottom - owner_outer.top).max(1);
        let mut x = owner_outer.left + (owner_width - width) / 2;
        let mut y = owner_outer.top + (owner_height - height) / 2;

        let monitor = MonitorFromWindow(owner, MONITOR_DEFAULTTONEAREST);
        if !monitor.is_null() {
            let mut info = MonitorInfo {
                cb_size: std::mem::size_of::<MonitorInfo>() as Uint,
                ..MonitorInfo::default()
            };
            if GetMonitorInfoW(monitor, &mut info) != 0 {
                let max_x = info.work.right.saturating_sub(width);
                let max_y = info.work.bottom.saturating_sub(height);
                x = if width <= info.work.right.saturating_sub(info.work.left) {
                    x.clamp(info.work.left, max_x)
                } else {
                    info.work.left
                };
                y = if height <= info.work.bottom.saturating_sub(info.work.top) {
                    y.clamp(info.work.top, max_y)
                } else {
                    info.work.top
                };
            }
        }

        SetWindowPos(
            stats,
            null_mut(),
            x,
            y,
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE,
        ) != 0
    }
}

/// Return a realized HWND's client size in physical pixels.
pub fn client_size_pixels(hwnd: *mut c_void) -> Option<(i32, i32)> {
    if hwnd.is_null() {
        return None;
    }
    unsafe {
        let mut rect = Rect::default();
        if GetClientRect(hwnd as Hwnd, &mut rect) == 0 {
            return None;
        }
        Some(((rect.right - rect.left).max(0), (rect.bottom - rect.top).max(0)))
    }
}

/// Move/resize one already-realized HWND using physical-pixel coordinates.
pub fn set_window_rect_pixels(
    hwnd: *mut c_void,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) -> bool {
    if hwnd.is_null() || width <= 0 || height <= 0 {
        return false;
    }
    unsafe {
        SetWindowPos(
            hwnd as Hwnd,
            null_mut(),
            x,
            y,
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE,
        ) != 0
    }
}

/// Scale a wx logical metric into the physical-pixel coordinate space used
/// by classic/theming-disabled child controls on wxMSW.  Normal wxButton
/// and wxTextCtrl children are DPI-realized by Windows in this application,
/// while controls switched to the classic theme (radio/check/static-box)
/// otherwise retain their logical coordinates.  Applying the monitor DPI
/// here keeps both families in the same coordinate system.
pub fn scale_classic_control_metric(hwnd: *mut c_void, logical: i32) -> i32 {
    if hwnd.is_null() {
        return logical;
    }
    unsafe {
        let dpi = GetDpiForWindow(hwnd as Hwnd).max(96);
        ((logical as i64 * dpi as i64 + 48) / 96)
            .clamp(i32::MIN as i64, i32::MAX as i64) as i32
    }
}

pub fn enable_modern_dpi_awareness() {
    // PER_MONITOR_AWARE_V2. This must run before wxWidgets creates any
    // window so Windows never falls back to bitmap scaling the process.
    const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: isize = -4;
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

fn embedded_icon_image(width: u8) -> Option<&'static [u8]> {
    let ico = include_bytes!("../../calc95.ico");
    if ico.len() < 6 || &ico[0..4] != [0, 0, 1, 0] {
        return None;
    }
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    for index in 0..count {
        let entry = 6 + index * 16;
        if entry + 16 > ico.len() || ico[entry] != width {
            continue;
        }
        let bytes = u32::from_le_bytes(ico[entry + 8..entry + 12].try_into().ok()?) as usize;
        let offset = u32::from_le_bytes(ico[entry + 12..entry + 16].try_into().ok()?) as usize;
        let end = offset.checked_add(bytes)?;
        if end <= ico.len() {
            return Some(&ico[offset..end]);
        }
    }
    None
}

pub fn set_calculator_icon(hwnd: *mut c_void) {
    if hwnd.is_null() {
        return;
    }
    unsafe {
        for (width, slot) in [(16u8, ICON_SMALL), (32u8, ICON_BIG)] {
            let Some(image) = embedded_icon_image(width) else { continue; };
            let icon = CreateIconFromResourceEx(
                image.as_ptr() as *mut u8,
                image.len() as Uint,
                1,
                0x0003_0000,
                width as i32,
                width as i32,
                LR_DEFAULTCOLOR,
            );
            if !icon.is_null() {
                // Keep the icon alive for the process lifetime; the frame may
                // continue to reference it after this message returns.
                let _ = SendMessageW(hwnd, WM_SETICON, slot, icon as isize);
            }
        }
    }
}

unsafe fn keep_companion_above_owner(companion: Hwnd) {
    if companion.is_null() || IsWindowVisible(companion) == 0 {
        return;
    }
    // An owned top-level window must remain in front of its owner, but it
    // must not become globally topmost over unrelated applications.
    let _ = SetWindowPos(
        companion,
        null_mut(),
        0,
        0,
        0,
        0,
        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
    );
}

unsafe fn companion_has_activation(companion: Hwnd) -> bool {
    !companion.is_null()
        && IsWindowVisible(companion) != 0
        && (GetForegroundWindow() == companion || GetActiveWindow() == companion)
}

/// Mouse activation is sent to the clicked child HWND on some wxMSW paths
/// rather than reliably reaching only the top-level frame. Therefore the
/// same guard is installed on Calculator and all of its current descendants.
/// Returning MA_NOACTIVATE keeps Statistics active while allowing the
/// original click message to continue to the Calculator control.
unsafe extern "system" fn companion_owner_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: usize,
    lparam: isize,
    _id: usize,
    ref_data: usize,
) -> isize {
    match message {
        WM_MOUSEACTIVATE => {
            let companion = ref_data as Hwnd;
            if companion_has_activation(companion) {
                keep_companion_above_owner(companion);
                return MA_NOACTIVATE;
            }
            DefSubclassProc(hwnd, message, wparam, lparam)
        }
        WM_NCDESTROY => {
            let _ = RemoveWindowSubclass(
                hwnd,
                Some(companion_owner_proc),
                COMPANION_OWNER_SUBCLASS_ID,
            );
            DefSubclassProc(hwnd, message, wparam, lparam)
        }
        _ => DefSubclassProc(hwnd, message, wparam, lparam),
    }
}

unsafe extern "system" fn install_companion_child_guard(hwnd: Hwnd, lparam: isize) -> Bool {
    let companion = lparam as Hwnd;
    let _ = SetWindowSubclass(
        hwnd,
        Some(companion_owner_proc),
        COMPANION_OWNER_SUBCLASS_ID,
        companion as usize,
    );
    1
}

unsafe extern "system" fn remove_companion_child_guard(hwnd: Hwnd, _lparam: isize) -> Bool {
    let _ = RemoveWindowSubclass(
        hwnd,
        Some(companion_owner_proc),
        COMPANION_OWNER_SUBCLASS_ID,
    );
    1
}

/// The companion subclass removes every Calculator-side mouse-activation
/// guard when Statistics is destroyed. This prevents stale HWND references
/// if the Statistics Box is closed and later rebuilt.
unsafe extern "system" fn companion_active_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: usize,
    lparam: isize,
    _id: usize,
    ref_data: usize,
) -> isize {
    match message {
        WM_NCDESTROY => {
            let owner = ref_data as Hwnd;
            if !owner.is_null() {
                let _ = RemoveWindowSubclass(
                    owner,
                    Some(companion_owner_proc),
                    COMPANION_OWNER_SUBCLASS_ID,
                );
                let _ = EnumChildWindows(owner, Some(remove_companion_child_guard), 0);
            }
            let _ = RemoveWindowSubclass(
                hwnd,
                Some(companion_active_proc),
                COMPANION_ACTIVE_SUBCLASS_ID,
            );
            DefSubclassProc(hwnd, message, wparam, lparam)
        }
        _ => DefSubclassProc(hwnd, message, wparam, lparam),
    }
}

pub fn install_companion_activation_guard(
    owner_hwnd: *mut c_void,
    companion_hwnd: *mut c_void,
) {
    unsafe {
        if owner_hwnd.is_null() || companion_hwnd.is_null() {
            return;
        }
        let owner = owner_hwnd as Hwnd;
        let companion = companion_hwnd as Hwnd;

        // wxFrame parentage is not sufficient to guarantee a native owned
        // top-level relationship on every wxMSW build. Set it explicitly so
        // Windows itself keeps Statistics above Calculator in the z-order.
        let _ = SetWindowLongPtrW(companion, GWLP_HWNDPARENT, owner as isize);

        let _ = SetWindowSubclass(
            owner,
            Some(companion_owner_proc),
            COMPANION_OWNER_SUBCLASS_ID,
            companion as usize,
        );
        let _ = EnumChildWindows(
            owner,
            Some(install_companion_child_guard),
            companion as isize,
        );
        let _ = SetWindowSubclass(
            companion,
            Some(companion_active_proc),
            COMPANION_ACTIVE_SUBCLASS_ID,
            owner as usize,
        );
        keep_companion_above_owner(companion);
    }
}

/// Explicitly activate the Statistics utility after it is shown. A wxFrame
/// SetFocus call alone can focus a child without making the top-level HWND
/// the foreground/active window, which made the old WM_MOUSEACTIVATE guard
/// ineffective because Windows still considered Calculator active.
pub fn activate_statistics_companion(companion_hwnd: *mut c_void) {
    if companion_hwnd.is_null() {
        return;
    }
    unsafe {
        let companion = companion_hwnd as Hwnd;
        keep_companion_above_owner(companion);
        let _ = SetForegroundWindow(companion);
        let _ = SetActiveWindow(companion);
    }
}

/// Whenever Calculator or Statistics is synchronized, reaffirm only the
/// owned-window z-order. This is deliberately not WS_EX_TOPMOST: Statistics
/// stays above Calculator but does not float above unrelated applications.
pub fn set_companion_application_active(companion_hwnd: *mut c_void, active: bool) {
    if !active || companion_hwnd.is_null() {
        return;
    }
    unsafe {
        keep_companion_above_owner(companion_hwnd as Hwnd);
    }
}

pub fn invalid_input_beep() {
    // MB_OK is the same default system sound used by the classic Calculator
    // for rejected keypad input.
    unsafe { let _ = MessageBeep(MB_OK); }
}

pub fn message(title: &str, body: &str) {
    let title = wide(title);
    let body = wide(body);
    unsafe {
        MessageBoxW(
            null_mut(),
            body.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

pub fn confirm(owner: *mut c_void, title: &str, body: &str) -> bool {
    let title = wide(title);
    let body = wide(body);
    unsafe {
        MessageBoxW(
            owner as Hwnd,
            body.as_ptr(),
            title.as_ptr(),
            MB_YESNO | MB_ICONQUESTION,
        ) == IDYES
    }
}

/// Return the currently selected UTF-16 range from a native EDIT control.
/// Empty selections deliberately return `None`, allowing callers to preserve
/// the calculator's traditional whole-display Copy command.
pub fn selected_text(hwnd: *mut c_void) -> Option<String> {
    if hwnd.is_null() {
        return None;
    }

    unsafe {
        let hwnd = hwnd as Hwnd;
        let mut start = 0u32;
        let mut end = 0u32;
        SendMessageW(
            hwnd,
            EM_GETSEL,
            &mut start as *mut u32 as usize,
            &mut end as *mut u32 as isize,
        );
        if end <= start {
            return None;
        }

        let len = GetWindowTextLengthW(hwnd).max(0) as usize;
        let mut text = vec![0u16; len + 1];
        let copied = GetWindowTextW(hwnd, text.as_mut_ptr(), text.len() as i32).max(0) as usize;
        let start = (start as usize).min(copied);
        let end = (end as usize).min(copied);
        (end > start).then(|| String::from_utf16_lossy(&text[start..end]))
    }
}

pub fn copy_text(text: &str) -> Result<(), String> {
    unsafe {
        if OpenClipboard(null_mut()) == 0 {
            return Err(CANNOT_OPEN_CLIPBOARD.into());
        }
        if EmptyClipboard() == 0 {
            CloseClipboard();
            return Err(CANNOT_OPEN_CLIPBOARD.into());
        }

        let wide_text = wide(text);
        let bytes = wide_text.len() * std::mem::size_of::<u16>();
        let memory = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if memory.is_null() {
            CloseClipboard();
            return Err(NOT_ENOUGH_MEMORY_FOR_DATA.into());
        }

        let target = GlobalLock(memory) as *mut u16;
        if target.is_null() {
            GlobalFree(memory);
            CloseClipboard();
            return Err(NOT_ENOUGH_MEMORY_FOR_DATA.into());
        }
        std::ptr::copy_nonoverlapping(wide_text.as_ptr(), target, wide_text.len());
        GlobalUnlock(memory);

        if SetClipboardData(CF_UNICODETEXT, memory).is_null() {
            GlobalFree(memory);
            CloseClipboard();
            return Err(NOT_ENOUGH_MEMORY_FOR_DATA.into());
        }
        // Ownership of memory transfers to the system after SetClipboardData succeeds.
        CloseClipboard();
    }
    Ok(())
}

pub fn paste_text() -> Result<Option<String>, String> {
    unsafe {
        if OpenClipboard(null_mut()) == 0 {
            return Err(CANNOT_OPEN_CLIPBOARD.into());
        }
        let memory = GetClipboardData(CF_UNICODETEXT);
        if memory.is_null() {
            CloseClipboard();
            return Ok(None);
        }
        let source = GlobalLock(memory) as *const u16;
        if source.is_null() {
            CloseClipboard();
            return Err(NOT_ENOUGH_MEMORY_FOR_DATA.into());
        }
        let mut len = 0usize;
        while *source.add(len) != 0 {
            len += 1;
        }
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(source, len));
        GlobalUnlock(memory);
        CloseClipboard();
        Ok(Some(text))
    }
}

pub(super) fn viewer_missing_message() -> &'static str {
    "hlp-viewer.exe was not found. Place it beside the Calculator executable."
}

pub(super) fn find_viewer() -> Option<std::path::PathBuf> {
    let mut candidates = Vec::new();
    if let Some(dir) = super::executable_dir() {
        candidates.push(dir.join("hlp-viewer.exe"));
    }
    if let Ok(dir) = std::env::current_dir() {
        candidates.push(dir.join("hlp-viewer.exe"));
    }
    super::first_file(candidates)
}

pub(super) fn append_system_help_candidates(
    candidates: &mut Vec<std::path::PathBuf>,
    filenames: &[&str],
) {
    if let Some(windir) = std::env::var_os("WINDIR") {
        let help = std::path::PathBuf::from(windir).join("HELP");
        candidates.extend(filenames.iter().map(|name| help.join(name)));
    }
}

#[cfg(test)]
mod backend_tests {
    use super::*;

    #[test]
    fn horizontal_centering_preserves_top_and_size() {
        unsafe {
            let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
            let window = CreateWindowExW(0, class.as_ptr(), class.as_ptr(), 0x80000000,
                37, 91, 320, 240, null_mut(), null_mut(), null_mut(), null_mut());
            assert!(!window.is_null());
            for width in [320, 780, 1100, 320] {
                assert_ne!(SetWindowPos(window, null_mut(), 37, 91, width, 240, SWP_NOZORDER | SWP_NOACTIVATE), 0);
                assert!(recenter_window_horizontally(window));
                let mut rect = Rect::default();
                assert_ne!(GetWindowRect(window, &mut rect), 0);
                let mut info = MonitorInfo { cb_size: std::mem::size_of::<MonitorInfo>() as Uint, ..MonitorInfo::default() };
                assert_ne!(GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut info), 0);
                assert_eq!(rect.left, info.work.left + (info.work.right - info.work.left - width) / 2);
                assert_eq!(rect.top, 91);
                assert_eq!((rect.right-rect.left, rect.bottom-rect.top), (width,240));
            }
            DestroyWindow(window);
        }
    }

    #[test]
    fn viewer_error_names_windows_companion() {
        assert!(viewer_missing_message().contains("hlp-viewer.exe"));
    }
}

const EXPRESSION_CLICK_AWAY_ID: usize = 0xCA1C_9510;
#[derive(Clone, Copy)]
struct ExpressionClickAway { frame: Hwnd, editor: Hwnd }

unsafe extern "system" fn expression_click_away_proc(
    hwnd: Hwnd, message: Uint, wparam: usize, lparam: isize, id: usize, data: usize,
) -> isize {
    let targets = &*(data as *const ExpressionClickAway);
    if message == WM_LBUTTONDOWN && hwnd != targets.editor && GetFocus() == targets.editor {
        // Before native press handling, so the clicked display/selector may
        // take focus normally. Non-focusable controls leave it on the frame.
        SetFocus(targets.frame);
    }
    if message == WM_NCDESTROY {
        RemoveWindowSubclass(hwnd, Some(expression_click_away_proc), id);
        drop(Box::from_raw(data as *mut ExpressionClickAway));
    }
    DefSubclassProc(hwnd, message, wparam, lparam)
}

unsafe extern "system" fn install_expression_child(hwnd: Hwnd, data: isize) -> Bool {
    let targets = *(data as *const ExpressionClickAway);
    if hwnd != targets.editor {
        let owned = Box::into_raw(Box::new(targets));
        if SetWindowSubclass(hwnd, Some(expression_click_away_proc), EXPRESSION_CLICK_AWAY_ID, owned as usize) == 0 {
            drop(Box::from_raw(owned));
        }
    }
    1
}

/// Static labels and graph buttons do not reliably bubble wx mouse events.
/// Install once, after the main calculator's children have been constructed.
pub fn install_expression_click_away(frame: *mut c_void, editor: *mut c_void) {
    if frame.is_null() || editor.is_null() { return; }
    let targets = ExpressionClickAway { frame: frame as Hwnd, editor: editor as Hwnd };
    unsafe {
        install_expression_child(frame as Hwnd, &targets as *const _ as isize);
        EnumChildWindows(frame as Hwnd, Some(install_expression_child), &targets as *const _ as isize);
    }
}

#[cfg(test)]
mod expression_focus_tests {
    use super::*;
    #[test]
    fn native_click_away_releases_editor_without_stealing_other_focus() {
        unsafe {
            let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
            let edit: Vec<u16> = "EDIT\0".encode_utf16().collect();
            let make = |class: &[u16], parent: Hwnd| CreateWindowExW(0, class.as_ptr(),
                class.as_ptr(), if parent.is_null() { 0x80000000 } else { 0x40000000 },
                0, 0, 80, 24, parent, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
            let frame = make(&class, std::ptr::null_mut());
            let editor = make(&edit, frame);
            let panel = make(&class, frame);
            let label = make(&class, panel);
            let display = make(&edit, frame);
            assert!(!frame.is_null() && !editor.is_null() && !panel.is_null() && !label.is_null() && !display.is_null());
            install_expression_click_away(frame as _, editor as _);
            for target in [panel, label, frame] {
                SetFocus(editor);
                assert_eq!(GetFocus(), editor);
                SendMessageW(target, WM_LBUTTONDOWN, 1, 0);
                assert_eq!(GetFocus(), frame, "outside press must release Function focus");
            }
            SetFocus(editor);
            SendMessageW(editor, WM_LBUTTONDOWN, 1, 0);
            assert_eq!(GetFocus(), editor, "editing must retain focus");
            SetFocus(display);
            SendMessageW(label, WM_LBUTTONDOWN, 1, 0);
            assert_eq!(GetFocus(), display, "unrelated selection context must survive");
            DestroyWindow(frame);
        }
    }
}

#[cfg(test)]
mod shortcut_character_tests {
    use super::*;
    thread_local! { static CHAR_COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
    unsafe extern "system" fn handled_character_proc(hwnd:Hwnd, message:Uint, wparam:usize, lparam:isize, _id:usize, _data:usize) -> isize {
        if message == WM_CHAR {
            CHAR_COUNT.with(|count| count.set(count.get()+1));
            return 0; // Stand in for wx discarding a handled key's character.
        }
        DefSubclassProc(hwnd,message,wparam,lparam)
    }

    #[repr(C)]
    struct NativeMessage {
        hwnd: Hwnd, message: Uint, wparam: usize, lparam: isize,
        time: u32, point: Point, private: u32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn IsDialogMessageW(dialog: Hwnd, message: *mut NativeMessage) -> Bool;
    }

    #[test]
    fn calculator_characters_bypass_native_dialog_mnemonics() {
        unsafe {
            let make = |class: &str, parent: Hwnd| CreateWindowExW(0, wide(class).as_ptr(),
                wide("").as_ptr(), if parent.is_null() { 0x80000000 } else { 0x40000000 },
                0, 0, 80, 24, parent, null_mut(), null_mut(), null_mut());
            let frame = make("STATIC", null_mut());
            let panel = make("STATIC", frame);
            let button = make("BUTTON", panel);
            let display = make("EDIT", panel);
            let function = make("EDIT", panel);
            assert!([frame,panel,button,display,function].iter().all(|h| !h.is_null()));
            let editor_code = SendMessageW(function, 0x0087, 0, 0);
            for target in [button,display,frame,panel] {
                let original = SendMessageW(target, 0x0087, 0, 0);
                SetWindowSubclass(target, Some(handled_character_proc), 0xCA1C_95FF, 0);
                install_keydown_translation(target as _);
                let code = SendMessageW(target, 0x0087, 0, 0);
                assert_ne!(code & 0x0080, 0, "calculator target must request characters before dialog preprocessing");
                assert_eq!(code & !0x0080, original & !0x0080, "preserve native selection and navigation flags");
                for key in [13,27] { assert_ne!(SendMessageW(target, 0x0087, key, 0) & 4, 0); }
                SetFocus(target); assert_eq!(GetFocus(), target);
                // Printable shortcuts, Backspace, Enter, and Ctrl+C's character
                // must reach wx, which suppresses characters for handled keys.
                for character in [b'7' as usize, b'+' as usize, 8, 13, 3] {
                    let mut message = NativeMessage { hwnd:target, message:WM_CHAR,
                        wparam:character, lparam:1, time:0, point:Point::default(), private:0 };
                    CHAR_COUNT.with(|count| count.set(0));
                    if target == frame || IsDialogMessageW(frame, &mut message) == 0 {
                        SendMessageW(target, WM_CHAR, character, 1);
                    }
                    assert_eq!(CHAR_COUNT.with(|count| count.get()), 1,
                        "character {character} must reach the handler, not dialog mnemonic processing");
                }
            }
            assert_eq!(SendMessageW(function, 0x0087, 0, 0), editor_code);
            SendMessageW(function, WM_CHAR, b'x' as usize, 1);
            assert_eq!(GetWindowTextLengthW(function), 1, "Function remains editable");
            DestroyWindow(frame);
        }
    }
}


#[path="windows_menu_flags.rs"]
mod menu_flags;
pub use menu_flags::install_language_flags;

#[cfg(test)]
mod button_repaint_tests {
    use super::*;
    #[link(name="user32")]
    unsafe extern "system" {
        fn GetUpdateRect(hwnd:Hwnd, rect:*mut Rect, erase:Bool)->Bool;
        fn ValidateRect(hwnd:Hwnd, rect:*const Rect)->Bool;
    }
    #[test]
    fn native_button_updates_schedule_classic_color_repaint() {
        unsafe {
            let button=CreateWindowExW(0,wide("BUTTON").as_ptr(),wide("ON").as_ptr(),0x90000000,-10000,-10000,80,32,null_mut(),null_mut(),null_mut(),null_mut());
            assert!(!button.is_null());
            install_classic_button_painter(button,255,0,0);
            let label=wide("ON");
            for (message,wparam,lparam) in [(0x000C,0,label.as_ptr() as isize),(BM_SETSTATE,1,0),(BM_SETSTATE,0,0),(WM_SETFOCUS,0,0),(WM_KILLFOCUS,0,0)] {
                ValidateRect(button,null_mut());
                SendMessageW(button,message,wparam,lparam);
                assert_ne!(GetUpdateRect(button,null_mut(),0),0,"native message {message:x} must schedule classic repaint");
            }
            ValidateRect(button,null_mut());
            install_classic_button_painter(button,0,80,96);
            assert_ne!(GetUpdateRect(button,null_mut(),0),0,"a layer color update must repaint even when its label is unchanged");
            ValidateRect(button,null_mut());
            install_classic_button_painter(button,0,80,96);
            assert_eq!(GetUpdateRect(button,null_mut(),0),0,"unchanged colors must not invalidate the keypad");
            DestroyWindow(button);
        }
    }
}
