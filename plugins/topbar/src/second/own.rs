//! What a bar beside the main one leaves out ("Several monitors" in the bar's settings), lent to the main bar's code for a call.

use super::dock::Hides;
use super::*;
use crate::{Opt, opt};
use i18n::style as st;

/// The parts a bar beside the main one shows.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Parts {
    start: bool,
    /// Pinned apps that are not running.
    pins: bool,
    tray: bool,
    clock: bool,
    /// Processor, memory and the mods' widgets.
    widgets: bool,
}

/// A bar's parts, and whether "Several monitors" takes Search off it.
type Dock = (Parts, bool);

thread_local! {
    static SEEN: RefCell<Vec<(isize, Dock)>> = const { RefCell::new(Vec::new()) }; // what the docks were placed for
}

/// `mon_id` of the monitor `m`.
pub(super) unsafe fn id_of(m: [i32; 4]) -> isize {
    crate::mon_id(MonitorFromPoint(POINT { x: (m[0] + m[2]) / 2, y: (m[1] + m[3]) / 2 }, MONITOR_DEFAULTTONEAREST))
}

/// The bar on the monitor `_mon`: the main one with the parts "Several monitors" leaves it.
fn of(_mon: isize) -> Dock {
    let has = |o| opt(o) == 0;
    let parts = Parts { start: has(Opt::SecondNoStart), pins: has(Opt::SecondNoPins), tray: has(Opt::SecondNoTray), clock: has(Opt::SecondNoClock), widgets: has(Opt::SecondNoWidgets) };
    (parts, opt(Opt::SecondNoSearch) != 0)
}

/// Runs `f` with what the bar on `mon` leaves out, and whether the pins that are not running are among it.
pub(super) fn lend<R>(mon: isize, f: impl FnOnce(Hides, bool) -> R) -> R {
    let (p, search) = of(mon);
    f(Hides { start: !p.start, search, tray: !p.tray, clock: !p.clock, widgets: !p.widgets }, !p.pins)
}

/// Once a second: whether a dock's settings changed since the last call.
pub(super) unsafe fn changed() -> bool {
    let now: Vec<_> = bars().into_iter().map(|(_, m)| id_of(m)).map(|id| (id, of(id))).collect();
    let same = SEEN.with_borrow(|s| s.len() != now.len() || *s == now); // bars that came or went were placed just now
    SEEN.set(now);
    !same
}

/// Whether `f` holds for one of the bars beside the main one, asked with its settings.
pub(super) unsafe fn any(f: impl Fn(Hides) -> bool) -> bool {
    bars().into_iter().any(|(_, m)| lend(id_of(m), |hides, _| f(hides)))
}

/// A dock beside the main one shows the bell.
pub(crate) unsafe fn any_bell() -> bool {
    crate::mac_dock() && any(|_| st::glass_cfg().bell)
}

/// A dock beside the main one has liquid glass.
pub(crate) unsafe fn any_liquid() -> bool {
    crate::mac_dock() && any(|_| st::glass_cfg().liquid)
}
