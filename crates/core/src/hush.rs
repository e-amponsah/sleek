//! One switch that puts several things out at once, and knows which of them were out before.

/// Whether all of them are out; `None` when there are none. Each has its name, and whether it is out.
pub fn out(all: &[(String, bool)]) -> Option<bool> {
    (!all.is_empty()).then(|| all.iter().all(|x| x.1))
}

/// Whether nobody is heard through the microphones in `used`, which have a name and whether they are only made up by a program.
/// Such a one passes on what a real one hears, so the real ones decide where there are any.
pub fn unheard(used: &[(String, bool)], out: &[String]) -> bool {
    let real = used.iter().any(|u| !u.1);
    !used.is_empty() && used.iter().filter(|u| !(real && u.1)).all(|u| out.contains(&u.0))
}

/// The ones that we put out: those that were out before stay so.
#[derive(Default)]
pub struct Hush(Vec<String>);
impl Hush {
    /// The ones to switch now.
    pub fn set(&mut self, all: &[(String, bool)], quiet: bool) -> Vec<String> {
        let other: Vec<String> = all.iter().filter(|x| x.1 != quiet).map(|x| x.0.clone()).collect();
        if quiet {
            self.0.extend(other.iter().cloned());
            return other;
        }
        let ours = std::mem::take(&mut self.0);
        let back: Vec<String> = other.iter().filter(|x| ours.contains(x)).cloned().collect();
        // Put out by somebody else: then all of them are meant. If our devices are
        // gone or already restored, leave those that were out before us alone.
        if ours.is_empty() {
            other
        } else {
            back
        }
    }
    /// The key of a keyboard often puts out only one. Somebody else has switched one since `before`: whether the others are to
    /// be out now as well, and the ones to switch for that. What was out on its own before stays so.
    pub fn follow(&mut self, before: &[(String, bool)], now: &[(String, bool)]) -> Option<(bool, Vec<String>)> {
        let turned = |to: bool| now.iter().any(|n| n.1 == to && before.iter().any(|b| b.0 == n.0 && b.1 != to));
        // When in doubt nobody is heard.
        let quiet = turned(true);
        if !quiet && (!turned(false) || self.0.is_empty() && out(before) != Some(true)) {
            return None;
        }
        Some((quiet, self.set(now, quiet)))
    }
}

/// Windows reports whether radios are enabled, the inverse of airplane mode.
/// Individual radios may be on in airplane mode or all off outside it.
pub fn airplane(request: Option<bool>, enabled: impl Fn() -> Option<bool>, set: impl FnOnce(bool) -> bool) -> Option<bool> {
    let current = !enabled()?;
    match request {
        Some(on) if on != current => {
            if !set(!on) {
                return None;
            }
            Some(!enabled()?)
        }
        _ => Some(current),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn airplane_mode_uses_the_system_switch_and_reads_it_back() {
        for on in [true, false] {
            let radio = std::cell::Cell::new(on);
            let set = |enabled| {
                radio.set(enabled);
                true
            };
            assert_eq!(airplane(Some(on), || Some(radio.get()), set), Some(on));
            assert_eq!(radio.get(), !on);
        }
        assert_eq!(airplane(None, || Some(true), |_| panic!()), Some(false));
        assert_eq!(airplane(Some(true), || Some(false), |_| panic!()), Some(true));
        assert_eq!(airplane(Some(true), || None, |_| panic!()), None);
        assert_eq!(airplane(Some(true), || Some(true), |_| false), None);
        assert_eq!(airplane(Some(true), || Some(true), |_| true), Some(false));
    }
    fn all(v: &[(&str, bool)]) -> Vec<(String, bool)> {
        v.iter().map(|(n, m)| (n.to_string(), *m)).collect()
    }
    #[test]
    fn quiet_only_when_none_is_left() {
        assert_eq!(out(&[]), None);
        assert_eq!(out(&all(&[("a", true), ("b", false)])), Some(false));
        assert_eq!(out(&all(&[("a", true), ("b", true)])), Some(true));
    }
    #[test]
    fn only_the_microphones_in_use_decide_whether_one_is_heard() {
        let out = |v: &[&str]| v.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        let (inner, both) = (all(&[("built-in", false)]), all(&[("built-in", false), ("headset", false)]));
        assert!(unheard(&inner, &out(&["built-in"])), "whatever the headset says, which nobody uses");
        assert!(!unheard(&inner, &out(&["headset"])));
        assert!(!unheard(&both, &out(&["built-in"])), "one of them still hears");
        assert!(unheard(&both, &out(&["built-in", "headset"])));
        assert!(!unheard(&[], &out(&["built-in"])));
        // One that takes the noise away sits between the program and the real one.
        let cleaned = all(&[("built-in", false), ("noise-cancelling", true)]);
        assert!(unheard(&cleaned, &out(&["built-in"])));
        assert!(!unheard(&cleaned, &out(&["noise-cancelling"])) && !unheard(&cleaned, &[]));
        assert!(unheard(&cleaned[1..], &out(&["noise-cancelling"])));
    }
    #[test]
    fn a_key_that_mutes_one_microphone_mutes_all() {
        let mut h = Hush::default();
        let (on, one) = (all(&[("headset", false), ("built-in", false)]), all(&[("headset", true), ("built-in", false)]));
        let both = all(&[("headset", true), ("built-in", true)]);
        assert_eq!(h.follow(&on, &on), None);
        assert_eq!(h.follow(&on, &one), Some((true, vec!["built-in".to_string()])));
        assert_eq!(h.follow(&both, &both), None, "what we did ourselves is no news");
        let back = all(&[("headset", false), ("built-in", true)]);
        assert_eq!(h.follow(&both, &back), Some((false, vec!["built-in".to_string()])));
        // Muted on its own before the key was pressed.
        assert_eq!(h.follow(&back, &both), Some((true, vec![])));
        let mut h = Hush::default();
        let (was, pressed) = (all(&[("a", false), ("b", true), ("c", false)]), all(&[("a", true), ("b", true), ("c", false)]));
        assert_eq!(h.follow(&was, &pressed), Some((true, vec!["c".to_string()])));
        assert_eq!(h.follow(&all(&[("a", true), ("b", true), ("c", true)]), &all(&[("a", false), ("b", true), ("c", true)])), Some((false, vec!["c".to_string()])));
        // All were out when we came, so the key means all of them.
        assert_eq!(Hush::default().follow(&both, &back), Some((false, vec!["built-in".to_string()])));
        // Only some were: nobody is heard who was not asked.
        assert_eq!(Hush::default().follow(&pressed, &was), None);
        // One that is plugged in or taken away is not switched.
        assert_eq!(Hush::default().follow(&on[..1], &both[1..]), None);
    }
    #[test]
    fn unplugging_a_device_does_not_restore_devices_that_were_already_out() {
        let mut h = Hush::default();
        assert_eq!(h.set(&all(&[("usb microphone", false), ("built-in microphone", true)]), true), ["usb microphone"]);
        // The USB microphone was disconnected; the built-in one was muted before us.
        assert!(h.set(&all(&[("built-in microphone", true)]), false).is_empty());
        // Without a preceding mute of our own, a later unmute still acts normally.
        assert_eq!(h.set(&all(&[("built-in microphone", true)]), false), ["built-in microphone"]);
    }

    #[test]
    fn restoring_only_our_devices_keeps_preexisting_disabled_radios_out() {
        let mut h = Hush::default();
        assert_eq!(h.set(&all(&[("Wi-Fi", false), ("Bluetooth", true)]), true), ["Wi-Fi"]);
        // Wi-Fi was turned back on manually while the general airplane setting was active.
        assert!(h.set(&all(&[("Wi-Fi", false), ("Bluetooth", true)]), false).is_empty());
    }
    #[test]
    fn what_was_out_before_stays_so() {
        let mut h = Hush::default();
        assert_eq!(h.set(&all(&[("a", false), ("b", true)]), true), ["a"]);
        // One that was plugged in since.
        assert_eq!(h.set(&all(&[("a", true), ("b", true), ("c", false)]), true), ["c"]);
        assert_eq!(h.set(&all(&[("a", true), ("b", true), ("c", true)]), false), ["a", "c"]);
        assert_eq!(h.set(&all(&[("a", true), ("b", true)]), false), ["a", "b"], "by somebody else");
    }
}
