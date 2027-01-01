//! Our mouse pointer in place of the one of Windows. Windows shows and moves it, so it is never late and is there above everything.
//! It stays when a program ends, so whoever puts it on has to take it off again: `off`, or `restore` from another process.
use crate::util::{self, Monitor};
use smooth_core::pointer::{bytes, Look, Shape};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Mutex;
use std::time::Duration;
use windows::Win32::Foundation::*;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::UI::WindowsAndMessaging::*;

enum Cmd {
    Wear(Option<Look>),
    Again,
    Off(Sender<()>),
}
/// Nothing runs before the first time it is switched on.
static TO: Mutex<Option<Sender<Cmd>>> = Mutex::new(None);

fn send(c: Cmd) -> bool {
    let to = TO.lock().unwrap_or_else(|e| e.into_inner());
    to.as_ref().is_some_and(|to| to.send(c).is_ok())
}

/// Look like this from now on, or like the one of Windows.
pub fn wear(look: Option<Look>) {
    if !send(Cmd::Wear(look)) && look.is_some() {
        let (to, from) = channel();
        let _ = to.send(Cmd::Wear(look));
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
fn put(shape: Shape, look: &Look, scale: f32) {
    let b = bytes(shape, look, scale);
    unsafe {
        if let Ok(h) = CreateIconFromResourceEx(&b, false, 0x30000, 0, 0, LR_DEFAULTCOLOR) {
            let h = HCURSOR(h.0);
            // Windows takes it over, unless it does not want it.
            if SetSystemCursor(h, SYSTEM_CURSOR_ID(shape.id())).is_err() {
                let _ = DestroyCursor(h);
            }
        }
    }
}

fn work(from: Receiver<Cmd>) {
    let mut look: Option<Look> = None;
    // What is on now, and the shapes still to come.
    let mut worn: Option<(Look, f32)> = None;
    let mut left = Shape::ALL.iter();
    let mut screens = util::monitors();
    let mut base = chosen();
    loop {
        let differ = look.is_some() && screens.iter().any(|m| m.scale != screens[0].scale);
        // One shape after the other, so that a slider that is being dragged does not have to wait for all of them.
        let wait = if left.len() > 0 && worn.is_some() { Some(Duration::ZERO) } else { differ.then_some(Duration::from_millis(100)) };
        let first = match wait {
            Some(t) => from.recv_timeout(t),
            None => from.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        let mut next = match first {
            Ok(c) => Some(c),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return restore(),
        };
        while let Some(c) = next {
            match c {
                Cmd::Wear(l) => look = l,
                Cmd::Again => {
                    (screens, base) = (util::monitors(), chosen());
                    // Nothing that Windows does takes ours off when there is none.
                    if look.is_some() {
                        worn = None;
                    }
                }
                Cmd::Off(done) => {
                    restore();
                    let _ = done.send(());
                    (look, worn) = (None, None);
                }
            }
            next = from.try_recv().ok();
        }
        let Some(l) = look else {
            if worn.take().is_some() {
                restore();
            }
            continue;
        };
        let now = (l, scale(&screens) * base);
        if worn != Some(now) {
            worn = Some(now);
            left = Shape::ALL.iter();
        }
        if let Some(shape) = left.next() {
            put(*shape, &now.0, now.1);
        }
    }
}
