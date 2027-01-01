//! Our mouse pointer in place of the one of Windows. Windows shows and moves it, so it is never late and is there above everything.
//! It stays when a program ends, so whoever puts it on has to take it off again: `off`, or `restore` from another process.
//!
//! When it glides, the one of Windows is an empty picture while the mouse moves, and a window shows ours behind it. Once that has come to
//! rest in the same place, the pointer of Windows is the whole one again and the window is gone.
use crate::util::{self, Monitor};
use smooth_core::glide::{cast, Cast, Effect, Glide, Mouse, Shake, Sheet};
use smooth_core::pointer::{bytes, draw, Look, Shape, Wear, UNIT};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::WindowsAndMessaging::*;

enum Cmd {
    Wear(Option<Wear>),
    Again,
    Off(Sender<()>),
}
/// Nothing runs before the first time it is switched on.
static TO: Mutex<Option<Sender<Cmd>>> = Mutex::new(None);
/// It waits for messages, so it has to get one to look at what it was sent.
static THREAD: AtomicU32 = AtomicU32::new(0);

fn send(c: Cmd) -> bool {
    let to = TO.lock().unwrap_or_else(|e| e.into_inner());
    let sent = to.as_ref().is_some_and(|to| to.send(c).is_ok());
    let thread = THREAD.load(SeqCst);
    if sent && thread != 0 {
        let _ = unsafe { PostThreadMessageW(thread, WM_APP, WPARAM(0), LPARAM(0)) };
    }
    sent
}

/// Look and move like this from now on, or like the one of Windows.
pub fn wear(wear: Option<Wear>) {
    if !send(Cmd::Wear(wear)) && wear.is_some() {
        let (to, from) = channel();
        let _ = to.send(Cmd::Wear(wear));
        THREAD.store(0, SeqCst);
        *TO.lock().unwrap_or_else(|e| e.into_inner()) = Some(to);
        let _ = std::thread::Builder::new().name("pointer".into()).spawn(move || work(from));
    }
}
/// Windows may have put its own back, or a screen is another size now.
pub fn again() {
    send(Cmd::Again);
}
/// Back to the one of Windows, and only returns when it is there. Does nothing if it was never another one.
pub fn off() {
    if TO.lock().unwrap_or_else(|e| e.into_inner()).is_none() {
        return;
    }
    let (done, wait) = channel();
    if !send(Cmd::Off(done)) || wait.recv_timeout(Duration::from_secs(2)).is_err() {
        restore();
    }
}
/// The pointers that are chosen in Windows, whoever has replaced them.
pub fn restore() {
    let _ = unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, None, Default::default()) };
}

/// How large the pointer is set to be in Windows, where 1 is the size it has at first.
fn chosen() -> f32 {
    util::reg_u32(HKEY_CURRENT_USER, r"Control Panel\Cursors", "CursorBaseSize").map_or(1.0, |n| n.clamp(32, 256) as f32 / 32.0)
}
/// The size of things on the screen the pointer is on.
fn scale(all: &[Monitor]) -> f32 {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    let on = |m: &&Monitor| (m.x..m.x + m.w).contains(&p.x) && (m.y..m.y + m.h).contains(&p.y);
    all.iter().find(on).or(all.first()).map_or(1.0, |m| m.scale)
}

/// The pointers of Windows as ours, and which of them are on.
struct Set {
    look: Look,
    scale: f32,
    /// Those that stay the same are made once. A gliding one is changed for nothing and back all the time.
    made: HashMap<(u32, bool), HICON>,
    /// Whether it is the unseen one, by `Shape::ALL`. `None` if it is not ours yet.
    on: [Option<bool>; Shape::ALL.len()],
}
impl Set {
    fn new(look: Look, scale: f32) -> Self {
        Set { look, scale, made: HashMap::new(), on: [None; Shape::ALL.len()] }
    }
    fn make(&self, shape: Shape) -> Option<HICON> {
        unsafe { CreateIconFromResourceEx(&bytes(shape, &self.look, self.scale), false, 0x30000, 0, 0, LR_DEFAULTCOLOR) }.ok()
    }
    /// `keep` when it will be wanted again.
    fn put(&mut self, n: usize, unseen: bool, keep: bool) {
        let shape = Shape::ALL[n];
        self.on[n] = Some(unseen);
        let drawn = if unseen { Shape::Unseen } else { shape };
        let h = if keep && !shape.moves() {
            let key = (drawn.id(), unseen);
            if !self.made.contains_key(&key) {
                let Some(h) = self.make(drawn) else { return };
                self.made.insert(key, h);
            }
            unsafe { CopyIcon(self.made[&key]) }.ok()
        } else {
            self.make(drawn)
        };
        if let Some(h) = h {
            let h = HCURSOR(h.0);
            // Windows takes it over, unless it does not want it.
            if unsafe { SetSystemCursor(h, SYSTEM_CURSOR_ID(shape.id())) }.is_err() {
                let _ = unsafe { DestroyCursor(h) };
            }
        }
    }
    /// One that is not as it should be. What has to wait or to work always shows itself.
    fn next(&self, unseen: bool) -> Option<usize> {
        (0..self.on.len()).find(|n| self.on[*n] != Some(unseen && !Shape::ALL[*n].moves()))
    }
}
impl Drop for Set {
    fn drop(&mut self) {
        for h in self.made.values() {
            let _ = unsafe { DestroyIcon(*h) };
        }
    }
}

/// A picture above all windows that no click ever reaches.
struct Layer {
    h: HWND,
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    /// The room there is for a picture.
    side: u32,
    shown: bool,
    /// When it was last put above the others.
    raised: Instant,
}
impl Layer {
    fn new() -> Option<Self> {
        unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
            unsafe { DefWindowProcW(h, m, w, l) }
        }
        unsafe {
            let hi = GetModuleHandleW(None).ok()?;
            let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hi.into(), lpszClassName: w!("SmoothPointer"), ..Default::default() };
            RegisterClassW(&wc);
            let style = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            let h = CreateWindowExW(style, wc.lpszClassName, None, WS_POPUP, 0, 0, 1, 1, None, None, Some(hi.into()), None).ok()?;
            let dc = CreateCompatibleDC(None);
            Some(Layer { h, dc, bitmap: HBITMAP::default(), old: HGDIOBJ::default(), bits: std::ptr::null_mut(), side: 0, shown: false, raised: Instant::now() })
        }
    }
    fn room(&mut self, side: u32) -> bool {
        if side <= self.side {
            return true;
        }
        let side = side.next_multiple_of(64);
        let head = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: side as i32, biHeight: -(side as i32), biPlanes: 1, biBitCount: 32, ..Default::default() };
        let info = BITMAPINFO { bmiHeader: head, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        unsafe {
            let Ok(new) = CreateDIBSection(Some(self.dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) else { return false };
            let old = SelectObject(self.dc, new.into());
            if self.side == 0 {
                self.old = old;
            } else {
                let _ = DeleteObject(self.bitmap.into());
            }
            (self.bitmap, self.bits, self.side) = (new, bits as _, side);
        }
        true
    }
    fn show(&mut self, c: &Cast) {
        if !self.room(c.w.max(c.h)) {
            return;
        }
        unsafe {
            let _ = GdiFlush();
            for (y, row) in c.bgra.chunks_exact(c.w as usize * 4).enumerate() {
                std::ptr::copy_nonoverlapping(row.as_ptr(), self.bits.add(y * self.side as usize * 4), row.len());
            }
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
            let (at, size) = (POINT { x: c.x, y: c.y }, SIZE { cx: c.w as i32, cy: c.h as i32 });
            let _ = UpdateLayeredWindow(self.h, None, Some(&at), Some(&size), Some(self.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA);
            // A menu that has opened since is above it, and there is no other pointer to be seen.
            if !self.shown || self.raised.elapsed() > Duration::from_millis(60) {
                let more = if self.shown { SET_WINDOW_POS_FLAGS(0) } else { SWP_SHOWWINDOW };
                let _ = SetWindowPos(self.h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | more);
                (self.shown, self.raised) = (true, Instant::now());
            }
        }
    }
    fn hide(&mut self) {
        if std::mem::take(&mut self.shown) {
            let _ = unsafe { ShowWindow(self.h, SW_HIDE) };
        }
    }
}
impl Drop for Layer {
    fn drop(&mut self) {
        unsafe {
            if self.side > 0 {
                SelectObject(self.dc, self.old);
                let _ = DeleteObject(self.bitmap.into());
            }
            let _ = DeleteDC(self.dc);
            let _ = DestroyWindow(self.h);
        }
    }
}

/// Be told what the mouse does, wherever it is.
fn listen(to: Option<HWND>) {
    let d = RAWINPUTDEVICE { usUsagePage: 1, usUsage: 2, dwFlags: if to.is_some() { RIDEV_INPUTSINK } else { RIDEV_REMOVE }, hwndTarget: to.unwrap_or_default() };
    let _ = unsafe { RegisterRawInputDevices(&[d], size_of::<RAWINPUTDEVICE>() as u32) };
}
fn held() -> bool {
    [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].into_iter().any(|k| unsafe { GetAsyncKeyState(k.0 as i32) } < 0)
}

/// What has come in since the last look.
#[derive(Default)]
struct News {
    moved: bool,
    clicked: bool,
    wheel: (i32, i32),
}
fn news() -> News {
    let (mut n, mut m) = (News::default(), MSG::default());
    while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
        if m.message == WM_INPUT {
            let (mut raw, mut size) = (RAWINPUT::default(), size_of::<RAWINPUT>() as u32);
            let got = unsafe { GetRawInputData(HRAWINPUT(m.lParam.0 as _), RID_INPUT, Some(&mut raw as *mut _ as _), &mut size, size_of::<RAWINPUTHEADER>() as u32) };
            if got != u32::MAX && raw.header.dwType == RIM_TYPEMOUSE.0 {
                let (flags, data) = unsafe { (raw.data.mouse.Anonymous.Anonymous.usButtonFlags as u32, raw.data.mouse.Anonymous.Anonymous.usButtonData as i16 as i32) };
                n.moved = true;
                n.clicked |= flags & (RI_MOUSE_LEFT_BUTTON_DOWN | RI_MOUSE_RIGHT_BUTTON_DOWN | RI_MOUSE_MIDDLE_BUTTON_DOWN) != 0;
                if flags & RI_MOUSE_WHEEL != 0 {
                    n.wheel.1 -= data;
                }
                if flags & RI_MOUSE_HWHEEL != 0 {
                    n.wheel.0 += data;
                }
            }
        }
        unsafe { DispatchMessageW(&m) };
    }
    n
}

/// The pointer as Windows shows it now: where, and which of `Shape::ALL`. `None` if a program draws its own, if there is none, if it
/// is the one for waiting, or above windows that ours would be below, such as Start.
fn real() -> (POINT, Option<usize>) {
    let mut c = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
    if unsafe { GetCursorInfo(&mut c) }.is_err() || c.flags != CURSOR_SHOWING {
        return (c.ptScreenPos, None);
    }
    let same = |s: &Shape| unsafe { LoadCursorW(None, PCWSTR(s.id() as usize as _)) }.is_ok_and(|h| h == c.hCursor);
    let n = Shape::ALL.iter().position(same).filter(|n| !Shape::ALL[*n].moves());
    let n = n.filter(|_| unsafe {
        let top = GetAncestor(WindowFromPoint(c.ptScreenPos), GA_ROOT);
        crate::indicator::layer(top).is_none_or(|l| l <= 1)
    });
    (c.ptScreenPos, n)
}

/// How much larger it gets when the mouse is shaken.
const LARGE: f32 = 3.0;
/// How long one shape takes to become another, in seconds.
const TURN: f32 = 0.07;
/// It stays in the window for this long after it has come to rest, or every small stop would change all of them twice.
const REST: Duration = Duration::from_millis(120);

/// The one in the window.
struct Flight {
    glide: Glide,
    /// Which one it is, which one it was, and how far it is on the way.
    shape: usize,
    before: usize,
    turned: f32,
    last: Instant,
    /// Since when nothing has moved.
    rest: Option<Instant>,
}

struct Worker {
    wear: Option<Wear>,
    screens: Vec<Monitor>,
    base: f32,
    set: Option<Set>,
    pointer: Option<Layer>,
    effect: Option<Layer>,
    sheets: HashMap<(usize, bool), Sheet>,
    flight: Option<Flight>,
    /// Where the mouse was when it last came to rest.
    rested: POINT,
    shake: Shake,
    started: Instant,
    shaken: bool,
    running: Option<(Effect, Instant, POINT)>,
}
impl Worker {
    /// What is to be put on, and the size of it.
    fn dress(&mut self, w: Wear) {
        let scale = scale(&self.screens) * self.base;
        if self.set.as_ref().is_none_or(|s| (s.look, s.scale) != (w.look, scale)) {
            self.set = Some(Set::new(w.look, scale));
            self.sheets.clear();
        }
    }
    /// Windows and news of the mouse, only for as long as something needs them.
    fn arrange(&mut self) {
        let (any, effects) = self.wear.map_or((false, false), |w| (w.glide.is_some() || w.shake || w.ring || w.scroll, w.ring || w.scroll));
        if any != self.pointer.is_some() {
            self.land();
            self.pointer = if any { Layer::new() } else { None };
            listen(self.pointer.as_ref().map(|l| l.h));
        }
        if effects != self.effect.is_some() {
            self.effect = if effects { Layer::new() } else { None };
            self.running = None;
        }
        if !self.wear.is_some_and(|w| w.shake) {
            (self.shake, self.shaken) = Default::default();
        }
    }
    /// The pointer of Windows is the whole one again.
    fn land(&mut self) {
        if let Some(f) = self.flight.take() {
            if let Some(set) = &mut self.set {
                set.put(f.shape, false, true);
            }
            if let Some(l) = &mut self.pointer {
                if l.shown {
                    // Both are in the same place for one picture, so that there never is none.
                    let _ = unsafe { DwmFlush() };
                    l.hide();
                }
            }
        }
    }
    fn hear(&mut self, n: &News) {
        let Some(w) = self.wear.filter(|_| n.moved) else { return };
        let (at, shape) = real();
        let small = scale(&self.screens);
        if w.shake {
            self.shaken = self.shake.step(at.x as f32 / small, self.started.elapsed().as_secs_f64()) && !held();
        }
        let wheel = (n.wheel.0.signum() as i8, n.wheel.1.signum() as i8);
        if n.clicked && w.ring {
            self.running = Some((Effect::Ring, Instant::now(), at));
        } else if wheel != (0, 0) && w.scroll {
            let e = Effect::Scroll(if wheel.1 == 0 { wheel.0 } else { 0 }, wheel.1);
            // While the wheel goes on turning it is not begun anew with every notch.
            if !self.running.is_some_and(|(was, at, _)| was == e && at.elapsed().as_secs_f32() < e.time() * 0.6) {
                self.running = Some((e, Instant::now(), at));
            }
        }
        let far = (at.x - self.rested.x).abs().max((at.y - self.rested.y).abs()) as f32 > 2.0 * small;
        let asked = far && w.glide.is_some() || self.shaken || w.glide.is_some() && (n.clicked || wheel != (0, 0));
        if let (None, true, Some(shape)) = (&self.flight, asked, shape) {
            let glide = Glide::new(w.glide.unwrap_or(0.0), small, at.x as f32, at.y as f32);
            self.flight = Some(Flight { glide, shape, before: shape, turned: 1.0, last: Instant::now(), rest: None });
        }
        if let Some(f) = self.flight.as_mut().filter(|_| wheel != (0, 0) && w.scroll) {
            f.glide.scrolled();
        }
    }
    /// One picture of the pointer. Returns whether there is another one to come.
    fn fly(&mut self, clicked: bool) -> bool {
        let (at, shape) = real();
        let (Some(f), Some(set), Some(layer)) = (&mut self.flight, &mut self.set, &mut self.pointer) else { return false };
        let Some(shape) = shape else {
            // Somewhere it cannot be. The next step of the mouse begins anew.
            self.rested = at;
            self.land();
            return false;
        };
        let dt = f.last.elapsed().as_secs_f32();
        f.last = Instant::now();
        if shape != f.shape {
            (f.before, f.shape, f.turned) = (f.shape, shape, 0.0);
        }
        f.turned = (f.turned + dt / TURN).min(1.0);
        let leans = matches!(Shape::ALL[shape], Shape::Arrow | Shape::Hand | Shape::Help);
        f.glide.step(Mouse { x: at.x as f32, y: at.y as f32, clicked, held: held(), leans, size: if self.shaken { LARGE } else { 1.0 } }, dt);
        if f.glide.home() && f.turned >= 1.0 {
            if f.rest.get_or_insert_with(Instant::now).elapsed() > REST {
                self.rested = at;
                self.land();
                return false;
            }
        } else {
            f.rest = None;
        }
        let pose = f.glide.pose();
        let large = pose.size > 1.02;
        let (look, scale) = (set.look, set.scale);
        let mut need = |n: usize| {
            self.sheets.entry((n, large)).or_insert_with(|| {
                let times = if large { LARGE } else { 1.0 };
                let whole = draw(Shape::ALL[n], &look, scale, 0.0);
                if !large {
                    return Sheet::new(&whole, 1.0);
                }
                let p = draw(Shape::ALL[n], &Look { size: look.size * times, ..look }, scale, 0.0);
                // A picture can only be so large, so it may be less than asked for.
                Sheet::new(&p, smooth_core::pointer::times(Shape::ALL[n], &look, scale, times))
            });
        };
        need(f.shape);
        need(f.before);
        let (now, was) = (&self.sheets[&(f.shape, large)], &self.sheets[&(f.before, large)]);
        let both = [(now, f.turned), (was, 1.0 - f.turned)];
        let first = !layer.shown;
        layer.show(&cast(&pose, if f.turned < 1.0 { &both } else { &both[..1] }));
        if first {
            let _ = unsafe { DwmFlush() };
        }
        if set.on[f.shape] != Some(true) {
            set.put(f.shape, true, true);
        }
        true
    }
    fn flash(&mut self) -> bool {
        let (Some((e, since, at)), Some(w), Some(layer)) = (self.running, self.wear, &mut self.effect) else { return false };
        let t = since.elapsed().as_secs_f32() / e.time();
        if t >= 1.0 {
            self.running = None;
            layer.hide();
            return false;
        }
        let at = if e == Effect::Ring { at } else { real().0 };
        let scale = self.set.as_ref().map_or(1.0, |s| s.scale) * w.look.size;
        layer.show(&e.cast((at.x as f32 + 0.5, at.y as f32 + 0.5), t, UNIT * scale, w.accent));
        true
    }
}

fn work(from: Receiver<Cmd>) {
    // The first look at the messages makes the place where they come in.
    let _ = news();
    THREAD.store(unsafe { GetCurrentThreadId() }, SeqCst);
    let now = Instant::now();
    let mut k = Worker {
        wear: None,
        screens: util::monitors(),
        base: chosen(),
        set: None,
        pointer: None,
        effect: None,
        sheets: HashMap::new(),
        flight: None,
        rested: POINT::default(),
        shake: Shake::default(),
        started: now,
        shaken: false,
        running: None,
    };
    loop {
        while let Ok(c) = from.try_recv() {
            match c {
                Cmd::Wear(w) => {
                    if w.is_none() && k.wear.is_some() {
                        k.flight = None;
                        k.set = None;
                        restore();
                    }
                    if w.and_then(|w| w.glide) != k.wear.and_then(|w| w.glide) {
                        k.land();
                    }
                    k.wear = w;
                    k.arrange();
                }
                Cmd::Again => {
                    (k.screens, k.base) = (util::monitors(), chosen());
                    if let Some(s) = &mut k.set {
                        s.on = Default::default();
                    }
                }
                Cmd::Off(done) => {
                    (k.wear, k.set, k.flight) = (None, None, None);
                    k.arrange();
                    restore();
                    let _ = done.send(());
                }
            }
        }
        if let Some(w) = k.wear {
            k.dress(w);
        }
        let n = news();
        k.hear(&n);
        // A mouse that is no longer moved is not shaken either, and nobody would say so.
        if k.shaken {
            k.shaken = k.shake.step(real().0.x as f32 / scale(&k.screens), k.started.elapsed().as_secs_f64());
        }
        let flies = k.fly(n.clicked);
        let busy = flies | k.flash();
        // One shape after the other, so that nothing has to wait for all of them.
        let kept = k.pointer.is_some();
        let left = k.set.as_mut().is_some_and(|s| {
            let next = s.next(flies);
            if let Some(n) = next {
                s.put(n, flies && !Shape::ALL[n].moves(), kept);
            }
            next.is_some()
        });
        if busy {
            let since = Instant::now();
            // It returns at once when there is no screen to draw to.
            if unsafe { DwmFlush() }.is_err() || since.elapsed() < Duration::from_micros(300) {
                std::thread::sleep(Duration::from_millis(4));
            }
            continue;
        }
        let differ = k.wear.is_some() && k.screens.iter().any(|m| m.scale != k.screens[0].scale);
        let wait = if left {
            0
        } else if differ {
            100
        } else {
            u32::MAX
        };
        unsafe { MsgWaitForMultipleObjects(None, false, wait, QS_ALLINPUT) };
    }
}
