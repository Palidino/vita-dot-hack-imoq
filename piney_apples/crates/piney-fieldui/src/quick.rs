//! Shortcuts, a port addition (the game has none).
//!
//! Items on the D-Pad: in the Items list, SELECT held with a direction puts
//! the item under the cursor on that direction (again takes it off); in a
//! field or dungeon the direction then opens TARGET (65) for that item
//! straight from the field. Only items that go to someone
//! (`check_item_useful` 1: drinks, antidotes, scrolls) are taken.
//!
//! Kite's skills on L1 + a face button: in the Skills list, SELECT held
//! with triangle, circle, cross or square puts the skill under the cursor
//! on it; in a field or dungeon, L1 held with that button opens TARGET for
//! the skill, refused (the buzz) where the Skills list refuses it: a town,
//! too little SP, a Data Drain the events hold.
//!
//! Either way TARGET closes to the field after, not to the list.
//!
//! The shortcuts are the player's, not the save's: a small text file the
//! runner names ([`open`]), one line a slot (`up 10 3`: an item's category
//! and id; `cross 45`: a skill). With none set the game plays as it did:
//! the D-Pad walks, L1 turns the camera and the lists are the game's.

use std::path::PathBuf;
use std::sync::Mutex;

use crate::ctrl::{Ctx, MenuCtrl, SE_BUZZ};
use crate::items::{self, Item, PLCOL};

/// The directions in the order of the pad's bits 12-15.
pub const NAMES: [&str; 4] = ["up", "right", "down", "left"];
/// The face buttons in the order of the pad's bits 4-7.
pub const FACES: [&str; 4] = ["triangle", "circle", "cross", "square"];
/// The face buttons' bits.
pub const FACE_BITS: u32 = 0xf0;

/// A slot of [`Shortcuts`] as [`crate::ctrl::MenuCtrl::quick_req`] and the
/// field carry it: 0-3 the directions, 4-7 the face buttons.
pub const FACE_SLOT: u8 = 4;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Slots {
    items: [Option<(i16, i16)>; 4],
    skills: [Option<i16>; 4],
}

struct Shortcuts {
    file: Option<PathBuf>,
    slots: Slots,
}

static SHORTCUTS: Mutex<Shortcuts> =
    Mutex::new(Shortcuts { file: None, slots: Slots { items: [None; 4], skills: [None; 4] } });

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

fn parse(text: &str) -> Slots {
    let mut slots = Slots::default();
    for line in text.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        let n = |k: usize| w.get(k).and_then(|v| v.parse::<i16>().ok());
        match (w.first(), n(1), n(2)) {
            (Some(name), Some(cat), Some(id)) => {
                if let Some(d) = NAMES.iter().position(|n| n == name) {
                    slots.items[d] = Some((cat, id));
                }
            }
            (Some(name), Some(skill), None) => {
                if let Some(f) = FACES.iter().position(|n| n == name) {
                    slots.skills[f] = Some(skill);
                }
            }
            _ => {}
        }
    }
    slots
}

fn text(slots: &Slots) -> String {
    let mut out = String::new();
    for (d, s) in slots.items.iter().enumerate() {
        if let Some((cat, id)) = s {
            out.push_str(&format!("{} {cat} {id}\n", NAMES[d]));
        }
    }
    for (f, s) in slots.skills.iter().enumerate() {
        if let Some(skill) = s {
            out.push_str(&format!("{} {skill}\n", FACES[f]));
        }
    }
    out
}

fn change(f: impl FnOnce(&mut Slots)) {
    let (file, body) = with(|s| {
        f(&mut s.slots);
        (s.file.clone(), text(&s.slots))
    });
    if let Some(file) = file
        && let Err(e) = std::fs::write(&file, body)
    {
        eprintln!("piney-fieldui: shortcuts: {}: {e}", file.display());
    }
}

/// Puts `key` in `slot` of `slots`, out of any other; in `slot` already,
/// takes it out.
fn toggle<T: PartialEq + Copy>(slots: &mut [Option<T>; 4], slot: usize, key: T) {
    let on = slots[slot] != Some(key);
    for s in slots.iter_mut() {
        if *s == Some(key) {
            *s = None;
        }
    }
    if on {
        slots[slot] = Some(key);
    }
}

/// Any direction has an item: the D-Pad is the shortcuts' in the field.
pub fn any() -> bool {
    with(|s| s.slots.items.iter().any(Option::is_some))
}

/// Any face button has a skill: L1 is the shortcuts' in the field.
pub fn any_skill() -> bool {
    with(|s| s.slots.skills.iter().any(Option::is_some))
}

/// The direction an item is on.
pub fn dir_of_item(cat: i16, id: i16) -> Option<usize> {
    with(|s| s.slots.items.iter().position(|v| *v == Some((cat, id))))
}

/// The face button a skill is on.
pub fn face_of_skill(skill: i16) -> Option<usize> {
    with(|s| s.slots.skills.iter().position(|v| *v == Some(skill)))
}

/// The first direction among a pad's bits.
pub fn dir_of_bits(bits: u32) -> Option<usize> {
    (0..4).find(|d| bits & (0x1000 << d) != 0)
}

/// The first face button among a pad's bits.
pub fn face_of_bits(bits: u32) -> Option<usize> {
    (0..4).find(|f| bits & (0x10 << f) != 0)
}

/// An item a shortcut takes: one used on someone.
pub fn takes(it: Item) -> bool {
    it.cat >= 0 && items::check_item_useful(i32::from(it.cat), i32::from(it.id)) == 1
}

/// Puts `it` on direction `d`, off any other; on `d` already, takes it off.
pub fn assign(d: usize, it: Item) {
    change(|s| toggle(&mut s.items, d, (i16::from(it.cat), it.id)));
}

/// Puts `skill` on face button `f`, off any other; on `f` already, takes
/// it off.
pub fn assign_skill(f: usize, skill: i16) {
    change(|s| toggle(&mut s.skills, f, skill));
}

/// The Items list's page and row that hold the player's `key`, if he
/// carries one.
pub fn find(x: &Ctx, key: (i16, i16)) -> Option<(i16, i16)> {
    (0..5).find_map(|page| {
        let list = items::item_list(&x.texts.items, x.save, 0, page);
        list.iter().position(|it| (i16::from(it.cat), it.id) == key).map(|row| (page as i16, row as i16))
    })
}

/// The Skills list's page and row that hold Kite's `skill`.
fn find_skill(x: &Ctx, skill: i16) -> Option<(i16, i16)> {
    let pages = if x.save.save.u8(PLCOL) == 0 { 5 } else { 6 };
    (0..pages).find_map(|page| {
        let list = items::skill_list(&x.texts.items, x.save, 0, page);
        list.iter().position(|&s| s == skill).map(|row| (page as i16, row as i16))
    })
}

/// A shortcut pushed in the field (`slot` as [`FACE_SLOT`] numbers them):
/// TARGET for its item or skill as if chosen in its list (the list set to
/// it), or the buzz where that list would refuse it, or for an empty slot.
pub fn open_target(m: &mut MenuCtrl, slot: usize, x: &mut Ctx) {
    let found = if slot < 4 {
        slot_item(slot).and_then(|key| find(x, key)).map(|at| (5, at))
    } else {
        slot_skill(slot - 4).filter(|&s| skill_allowed(x, s)).and_then(|s| find_skill(x, s)).map(|at| (4, at))
    };
    let Some((menu, (page, row))) = found.filter(|_| x.world.game.area != 0) else {
        x.se(SE_BUZZ);
        return;
    };
    let n = m.list_at(menu);
    let l = &mut m.lists[n];
    l.page = page;
    let count = if menu == 5 {
        let list = items::item_list(&x.texts.items, x.save, 0, i32::from(page));
        list.iter().filter(|it| it.cat >= 0).count() as i16
    } else {
        items::skill_count(&x.texts.items, x.save, 0, i32::from(page))
    };
    items::fit_list(l, count);
    l.select = row;
    if row < l.dy {
        l.dy = row;
    } else if row >= l.dy + l.y.max(1) {
        l.dy = row - l.y.max(1) + 1;
    }
    m.mode = 0;
    m.first_time = 1;
    m.open_menu(65, x);
    m.quick_from = Some(menu);
}

fn slot_item(d: usize) -> Option<(i16, i16)> {
    with(|s| s.slots.items[d])
}

fn slot_skill(f: usize) -> Option<i16> {
    with(|s| s.slots.skills[f])
}

/// The Skills list's own refusals past the town's: too little SP, a Data
/// Drain while the events hold operation 17 or `eventStatus[40]`.
fn skill_allowed(x: &mut Ctx, skill: i16) -> bool {
    let cost = x.texts.items.skill(i32::from(skill)).map_or(0, |p| p.cost);
    let sp = x.world.player().map_or(0, |p| p.sp);
    if i32::from(sp) < cost {
        return false;
    }
    !((2..=5).contains(&skill)
        && (!crate::menus::check_operate(x, 17, 0) || x.save.save.u8(items::EVENT_STATUS + 40) != 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_reads_back() {
        let slots = Slots { items: [Some((10, 3)), None, Some((11, 40)), None], skills: [None, None, Some(45), Some(2)] };
        assert_eq!(parse(&text(&slots)), slots);
        let read = parse("left 10 1\nnonsense\nup x 2\ncross 7\n");
        assert_eq!(read.items, [None, None, None, Some((10, 1))]);
        assert_eq!(read.skills, [None, None, Some(7), None]);
        assert_eq!(dir_of_bits(0x4000), Some(2));
        assert_eq!(dir_of_bits(0x0010), None);
        assert_eq!(face_of_bits(0x0040), Some(2));
    }

    #[test]
    fn a_second_push_takes_it_off() {
        let mut s = [None; 4];
        toggle(&mut s, 1, 9);
        assert_eq!(s, [None, Some(9), None, None]);
        toggle(&mut s, 3, 9);
        assert_eq!(s, [None, None, None, Some(9)]);
        toggle(&mut s, 3, 9);
        assert_eq!(s, [None; 4]);
    }
}
