//! Motion: popups fade and slide in, and values glide to their targets instead of jumping. All of it is off when
//! Windows' "show animations" setting is off.
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Instant;
use windows::core::{w, BOOL, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const TIMER: usize = 0x4658;
const MS: f32 = 160.0;
const RISE: i32 = 10;
const OUT_MS: f32 = 130.0;
const FALL: f32 = 8.0;

thread_local! {
    /// Windows that are appearing: start time and final position.
    static APPEAR: RefCell<HashMap<isize, (Instant, i32, i32)>> = RefCell::default();
    /// Pictures of closed windows that are fading away: start time and first position.
    static GHOSTS: RefCell<HashMap<isize, (Instant, i32, i32)>> = RefCell::default();
}

pub fn enabled() -> bool {
    let mut on = BOOL(1);
    let _ = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    on.as_bool()
}

fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

unsafe fn layered(h: HWND, on: bool) {
    let style = GetWindowLongPtrW(h, GWL_EXSTYLE);
    let bit = WS_EX_LAYERED.0 as isize;
    SetWindowLongPtrW(h, GWL_EXSTYLE, if on { style | bit } else { style & !bit });
}

/// Call before the window is shown, so that it does not flash at full strength.
pub fn veil(h: HWND) {
    if enabled() {
        unsafe {
            layered(h, true);
            let _ = SetLayeredWindowAttributes(h, COLORREF(0), 0, LWA_ALPHA);
        }
    }
}

/// Call once the veiled window is shown at its place.
pub fn appear(h: HWND) {
    if !enabled() {
        return;
    }
    let mut r = RECT::default();
    unsafe {
        if GetWindowRect(h, &mut r).is_err() {
            layered(h, false);
            return;
        }
        APPEAR.with_borrow_mut(|m| m.insert(h.0 as isize, (Instant::now(), r.left, r.top)));
        let _ = SetWindowPos(h, None, r.left, r.top + RISE, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        if SetTimer(Some(h), TIMER, 10, Some(frame)) == 0 {
            finish(h, r.left, r.top);
        }
    }
}

unsafe fn finish(h: HWND, x: i32, y: i32) {
    APPEAR.with_borrow_mut(|m| m.remove(&(h.0 as isize)));
    let _ = KillTimer(Some(h), TIMER);
    let _ = SetWindowPos(h, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
    layered(h, false);
    let _ = InvalidateRect(Some(h), None, false);
}

unsafe extern "system" fn frame(h: HWND, _: u32, _: usize, _: u32) {
    let Some((since, x, y)) = APPEAR.with_borrow(|m| m.get(&(h.0 as isize)).copied()) else {
        let _ = KillTimer(Some(h), TIMER);
        return;
    };
    let t = since.elapsed().as_secs_f32() * 1000.0 / MS;
    if t >= 1.0 {
        finish(h, x, y);
        return;
    }
    let e = ease(t);
    let _ = SetLayeredWindowAttributes(h, COLORREF(0), (e * 255.0) as u8, LWA_ALPHA);
    let _ = SetWindowPos(h, None, x, y + ((1.0 - e) * RISE as f32) as i32, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
}

/// Call just before a popup is hidden or destroyed: a picture of it stays behind and fades out, so that the window
/// itself closes at once and nothing else has to wait.
pub fn depart(h: HWND) {
    unsafe {
        let child = GetWindowLongPtrW(h, GWL_STYLE) & WS_CHILD.0 as isize != 0;
        if !enabled() || child || !IsWindowVisible(h).as_bool() {
            return;
        }
        let mut r = RECT::default();
        if GetWindowRect(h, &mut r).is_err() {
            return;
        }
        let size = SIZE { cx: r.right - r.left, cy: r.bottom - r.top };
        let at = POINT { x: r.left, y: r.top };
        let screen = GetDC(None);
        let mem = CreateCompatibleDC(Some(screen));
        let bmp = CreateCompatibleBitmap(screen, size.cx, size.cy);
        let before = SelectObject(mem, bmp.into());
        let copied = BitBlt(mem, 0, 0, size.cx, size.cy, Some(screen), at.x, at.y, SRCCOPY | CAPTUREBLT).is_ok();
        let appearing = APPEAR.with_borrow(|m| m.get(&(h.0 as isize)).copied());
        if let Some((_, x, y)) = appearing {
            finish(h, x, y);
        }
        let style = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE;
        let owner = GetWindow(h, GW_OWNER).ok();
        if copied {
            if let Ok(g) = CreateWindowExW(style, w!("STATIC"), PCWSTR::null(), WS_POPUP, at.x, at.y, size.cx, size.cy, owner, None, None, None) {
                // Keep the rounded corners of the window.
                let region = CreateRectRgn(0, 0, 0, 0);
                if GetWindowRgn(h, region) == RGN_ERROR || SetWindowRgn(g, Some(region), false) == 0 {
                    let _ = DeleteObject(region.into());
                }
                let blend = blend(255);
                let shown = UpdateLayeredWindow(g, Some(screen), Some(&at), Some(&size), Some(mem), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA).is_ok();
                if shown && SetTimer(Some(g), TIMER, 10, Some(leave)) != 0 {
                    GHOSTS.with_borrow_mut(|m| m.insert(g.0 as isize, (Instant::now(), at.x, at.y)));
                    let _ = ShowWindow(g, SW_SHOWNOACTIVATE);
                } else {
                    let _ = DestroyWindow(g);
                }
            }
        }
        SelectObject(mem, before);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        ReleaseDC(None, screen);
    }
}

fn blend(alpha: u8) -> BLENDFUNCTION {
    BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: alpha, AlphaFormat: 0 }
}

unsafe extern "system" fn leave(h: HWND, _: u32, _: usize, _: u32) {
    let ghost = GHOSTS.with_borrow(|m| m.get(&(h.0 as isize)).copied());
    let t = ghost.map_or(1.0, |g| g.0.elapsed().as_secs_f32() * 1000.0 / OUT_MS);
    let (Some((_, x, y)), true) = (ghost, t < 1.0) else {
        GHOSTS.with_borrow_mut(|m| m.remove(&(h.0 as isize)));
        let _ = KillTimer(Some(h), TIMER);
        let _ = DestroyWindow(h);
        return;
    };
    let at = POINT { x, y: y + (t * t * FALL) as i32 };
    let blend = blend(((1.0 - t * t) * 255.0) as u8);
    let _ = UpdateLayeredWindow(h, None, Some(&at), None, None, None, COLORREF(0), Some(&blend), ULW_ALPHA);
}

/// Fade the main window out before it is destroyed. This one waits, as the program ends right after.
pub fn dissolve(h: HWND) {
    if !enabled() {
        return;
    }
    unsafe {
        if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() {
            return;
        }
        layered(h, true);
        let since = Instant::now();
        loop {
            let t = since.elapsed().as_secs_f32() * 1000.0 / MS;
            if t >= 1.0 {
                break;
            }
            let _ = SetLayeredWindowAttributes(h, COLORREF(0), ((1.0 - ease(t)) * 255.0) as u8, LWA_ALPHA);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let _ = ShowWindow(h, SW_HIDE);
    }
}

/// What a gliding value belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Glide {
    TabX(u64),
    TabW(u64),
    TabOn(u64),
    SideY(u64),
    SideX(u64),
    GroupX(u8),
    NewTab,
    Scroll,
    SideScroll,
    Enter,
    /// The room a closed tab still takes: its width on the top bar, its height on the side bar.
    Gone(u64),
}

/// Values in pixels or thousandths that move towards a target: `(now, target)`.
#[derive(Default)]
pub struct Glides(HashMap<Glide, (f32, f32)>, Option<Instant>);

impl Glides {
    /// The value to draw now. A new one starts at `from`. The second part is true while it is still moving.
    pub fn to(&mut self, key: Glide, to: f32, from: f32) -> (f32, bool) {
        let v = self.0.entry(key).or_insert((from, to));
        v.1 = to;
        if !enabled() {
            v.0 = to;
        }
        (v.0, v.0 != to)
    }
    pub fn get(&self, key: Glide) -> Option<f32> {
        self.0.get(&key).map(|v| v.0)
    }
    pub fn put(&mut self, key: Glide, now: f32, to: f32) {
        self.0.insert(key, if enabled() { (now, to) } else { (to, to) });
    }
    pub fn has_tabs(&self) -> bool {
        self.0.keys().any(|k| matches!(k, Glide::TabW(_) | Glide::SideY(_)))
    }
    pub fn retain(&mut self, keep: impl Fn(Glide) -> bool) {
        self.0.retain(|k, _| keep(*k));
    }
    pub fn moving(&self) -> bool {
        self.0.values().any(|v| v.0 != v.1)
    }
    /// Move by the time that has passed, so that extra calls in a row do not skip the animation.
    pub fn step(&mut self) {
        let now = Instant::now();
        let ms = self.1.map_or(16.0, |t| now.duration_since(t).as_secs_f32() * 1000.0).min(40.0);
        let k = 1.0 - 0.78_f32.powf(ms / 16.0);
        for v in self.0.values_mut() {
            v.0 += (v.1 - v.0) * k;
            if (v.1 - v.0).abs() < 0.8 {
                v.0 = v.1;
            }
        }
        self.1 = self.moving().then_some(now);
    }
}
