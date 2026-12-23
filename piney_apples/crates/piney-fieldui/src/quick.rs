//! D-Pad shortcuts, a port addition (the game has none). In the Items
//! list, SELECT held with a direction puts the item under the cursor on
//! that direction (again takes it off); in a field or dungeon the
//! direction then opens TARGET (65) for that item straight from the field,
//! and the menu closes to the field after. Only items that go to someone
//! (`check_item_useful` 1: drinks, antidotes, scrolls) are taken.
//!
//! The shortcuts are the player's, not the save's: a small text file the
//! runner names ([`open`]), one line a direction (`up 10 3`: the item's
//! category and id). With none set the game plays as it did: the D-Pad
//! walks and the Items list is the game's.

use std::path::PathBuf;
use std::sync::Mutex;

use crate::ctrl::{Ctx, MenuCtrl, SE_BUZZ};
use crate::items::{self, Item};

/// The directions in the order of the pad's bits 12-15.
pub const NAMES: [&str; 4] = ["up", "right", "down", "left"];

struct Shortcuts {
    file: Option<PathBuf>,
    slots: [Option<(i16, i16)>; 4],
}

static SHORTCUTS: Mutex<Shortcuts> = Mutex::new(Shortcuts { file: None, slots: [None; 4] });

fn with<R>(f: impl FnOnce(&mut Shortcuts) -> R) -> R {
    f(&mut SHORTCUTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner))
}

/// Reads the shortcuts from `file` (none when it is missing), and keeps
/// them there from now on.
pub fn open(file: PathBuf) {
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let slots = parse(&text);
    with(|s| {
        s.file = Some(file);
        s.slots = slots;
    });
}

fn parse(text: &str) -> [Option<(i16, i16)>; 4] {
    let mut slots = [None; 4];
    for line in text.lines() {
        let mut w = line.split_whitespace();
        let (Some(name), Some(cat), Some(id)) = (w.next(), w.next(), w.next()) else { continue };
        let (Some(d), Ok(cat), Ok(id)) = (NAMES.iter().position(|&n| n == name), cat.parse(), id.parse()) else {
            continue;
        };
        slots[d] = Some((cat, id));
    }
    slots
}

fn text(slots: &[Option<(i16, i16)>; 4]) -> String {
    let mut out = String::new();
    for (d, s) in slots.iter().enumerate() {
        if let Some((cat, id)) = s {
            out.push_str(&format!("{} {cat} {id}\n", NAMES[d]));
        }
    }
    out
}

/// The four directions' items (category, id).
pub fn slots() -> [Option<(i16, i16)>; 4] {
    with(|s| s.slots)
}

/// Any direction has an item: the D-Pad is the shortcuts' in the field.
pub fn any() -> bool {
    slots().iter().any(Option::is_some)
}

/// The direction an item is on.
pub fn dir_of_item(cat: i16, id: i16) -> Option<usize> {
    slots().iter().position(|s| *s == Some((cat, id)))
}

/// The first direction among a pad's bits.
pub fn dir_of_bits(bits: u32) -> Option<usize> {
    (0..4).find(|d| bits & (0x1000 << d) != 0)
}

/// An item a shortcut takes: one used on someone.
pub fn takes(it: Item) -> bool {
    it.cat >= 0 && items::check_item_useful(i32::from(it.cat), i32::from(it.id)) == 1
}

/// Puts `it` on direction `d`, off any other; on `d` already, takes it off.
/// Whether it is on `d` now.
pub fn assign(d: usize, it: Item) -> bool {
    let key = (i16::from(it.cat), it.id);
    let (on, file, body) = with(|s| {
        let on = s.slots[d] != Some(key);
        for slot in s.slots.iter_mut() {
            if *slot == Some(key) {
                *slot = None;
            }
        }
        if on {
            s.slots[d] = Some(key);
        }
        (on, s.file.clone(), text(&s.slots))
    });
    if let Some(file) = file {
        if let Err(e) = std::fs::write(&file, body) {
            eprintln!("piney-fieldui: D-Pad shortcuts: {}: {e}", file.display());
        }
    }
    on
}

/// The Items list's page and row that hold the player's `key`, if he
/// carries one.
pub fn find(x: &Ctx, key: (i16, i16)) -> Option<(i16, i16)> {
    (0..5).find_map(|page| {
        let list = items::item_list(&x.texts.items, x.save, 0, page);
        list.iter().position(|it| (i16::from(it.cat), it.id) == key).map(|row| (page as i16, row as i16))
    })
}

/// A shortcut's direction pushed in the field: TARGET for its item as if
/// chosen in Items (the list set to it), or the buzz when the direction is
/// empty, none is carried or the area takes no items (a town).
pub fn open_target(m: &mut MenuCtrl, d: usize, x: &mut Ctx) {
    let found = slots()[d].and_then(|key| find(x, key)).filter(|_| x.world.game.area != 0);
    let Some((page, row)) = found else {
        x.se(SE_BUZZ);
        return;
    };
    let n = m.list_at(5);
    let l = &mut m.lists[n];
    l.page = page;
    let list = items::item_list(&x.texts.items, x.save, 0, i32::from(page));
    let count = list.iter().filter(|it| it.cat >= 0).count() as i16;
    items::fit_list(l, count);
    l.select = row;
    if row < l.dy {
        l.dy = row;
    } else if row >= l.dy + l.y.max(1) {
        l.dy = row - l.y.max(1) + 1;
    }
    m.quick_item = true;
    m.open_req = 65;
    m.mode = 0;
    m.first_time = 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_reads_back() {
        let slots = [Some((10, 3)), None, Some((11, 40)), None];
        assert_eq!(parse(&text(&slots)), slots);
        assert_eq!(parse("left 10 1\nnonsense\nup x 2\n"), [None, None, None, Some((10, 1))]);
        assert_eq!(dir_of_bits(0x4000), Some(2));
        assert_eq!(dir_of_bits(0x0010), None);
    }
}
