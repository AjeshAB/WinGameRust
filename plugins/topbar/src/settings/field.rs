//! Bar settings: inline text field editing.

use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum FieldMode {
    ShotPrefix,
}

/// The one text box open in the settings window, drawn in its row (no pop-up window).
pub(super) struct Field {
    pub(super) mode: FieldMode,
    pub(super) line: Line,
    pub(super) error: String,
}

thread_local! {
    pub(super) static FIELD: RefCell<Option<Field>> = const { RefCell::new(None) };
    pub(super) static COPIED: Cell<Option<usize>> = const { Cell::new(None) }; // the About row whose text was just copied
}

pub(super) fn open_field(mode: FieldMode, text: String) {
    FIELD.set(Some(Field { mode, line: Line::selected(text), error: String::new() }));
    COPIED.set(None);
}

unsafe fn field_commit(h: HWND) {
    let Some((mode, text)) = FIELD.with_borrow(|f| f.as_ref().map(|f| (f.mode, f.line.text.clone()))) else { return };
    let res = match mode {
        FieldMode::ShotPrefix => screenshots::save_prefix(&text),
    };
    match res {
        Ok(()) => FIELD.with(|f| *f.borrow_mut() = None),
        Err(e) => FIELD.with(|f| {
            if let Some(fl) = f.borrow_mut().as_mut() {
                fl.error = e;
                fl.line.collapse();
            }
        }),
    }
    InvalidateRect(h, null(), 0);
}

/// None denotes the search box. Inline fields keep their own paste rules and limits.
fn with_line<R>(op: impl FnOnce(&mut Line, Option<FieldMode>, usize) -> R) -> R {
    FIELD.with_borrow_mut(|field| match field {
        Some(f) => op(&mut f.line, Some(f.mode), 60),
        None => Q.with_borrow_mut(|q| op(q, None, 64)),
    })
}

fn changed() {
    FIELD.with_borrow_mut(|field| match field {
        Some(f) => f.error.clear(),
        None => {
            RESET_ARMED.set(false);
            SEARCH_F.set(true);
            IN_SIDE.set(false);
            FOCUS.set(None);
            SCROLL.set(0);
        }
    });
}

pub(super) unsafe fn edit_key(h: HWND, vk: u16) -> bool {
    let field = FIELD.with_borrow(Option::is_some);
    if field && vk == VK_RETURN {
        field_commit(h);
        return true;
    }
    if field && vk == VK_ESCAPE {
        FIELD.take();
        InvalidateRect(h, null(), 0);
        return true;
    }
    if !field && !SEARCH_F.get() && vk != VK_BACK {
        return false;
    }
    let (handled, modified) = with_line(|line, mode, limit| {
        let before = line.text.clone();
        (line.key(h, vk, mode, limit), line.text != before)
    });
    if modified {
        changed();
        super::invalidate(); // Delete can change search results without a WM_CHAR
    } else if handled {
        InvalidateRect(h, null(), 0);
    }
    handled || field
}

pub(super) unsafe fn edit_char(h: HWND, unit: u16) {
    with_line(|line, _, limit| line.character(unit, limit));
    changed();
    InvalidateRect(h, null(), 0);
}

thread_local! {
    pub(super) static SELECTING: Cell<bool> = const { Cell::new(false) };
}

pub(super) unsafe fn point(h: HWND, x: i32, press: bool) {
    let extend = !press || GetKeyState(VK_SHIFT as i32) < 0;
    with_line(|line, _, _| line.point(x, extend));
    if press {
        SELECTING.set(true);
        SetCapture(h);
    }
    InvalidateRect(h, null(), 0);
}
