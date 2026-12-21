//! One character, level 45. Writer commands operate on a private candidate.
//! Request namespaces in `workshop_orders` and `craft_receipts` are independent.
use crate::chart::StatechartView;
use stateright::{Model, Property};

#[derive(Clone, Copy)]
pub(crate) struct Economy;

// Gear codes are from server-db/src/registry.rs. Companion stays disabled.
const ITEMS: [&[u8]; 12] = [
    &[21],
    &[2],
    &[8, 59],
    &[61, 48],
    &[35],
    &[30],
    &[23],
    &[22],
    &[28, 36],
    &[28, 36],
    &[47],
    &[],
];

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum Lease {
    Idle,
    Reserved,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) struct Sheet {
    slots: [u8; 12],
    version: u8,
    stale_write: bool,
    lease: Lease,
    busy_write: bool,
    marks: u8,
    seals: u8,
    herbs: u8,
    pearls: u8,
    tonics: u8,
    charms: u8,
    receipts: u8,
    bad_rollback: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Action {
    Reserve,
    Retire,
    Equip { slot: usize, item: u8, expected: u8 },
    Craft { tx: u8, fail: bool },
}

impl Sheet {
    fn equip(&mut self, slot: usize, item: u8, expected: u8) {
        if self.lease == Lease::Reserved || self.version != expected {
            return;
        }
        let mut next = self.slots;
        next[slot] = item;
        if slot == 2 && item == 8 {
            next[3] = 0;
        }
        if next == self.slots || (next[2] == 8 && next[3] != 0) {
            return;
        }
        let mut rare = [false; 2];
        for (i, &id) in next.iter().enumerate() {
            if id == 0 {
                continue;
            }
            if !ITEMS[i].contains(&id) || next[..i].contains(&id) {
                return;
            }
            let grade = match id {
                35 | 47 => 1,
                36 | 48 => 0,
                _ => continue,
            };
            if std::mem::replace(&mut rare[grade], true) {
                return;
            }
        }
        self.slots = next;
        self.version += 1;
    }

    fn craft(&mut self, tx: u8, fail: bool) {
        if self.receipts & tx != 0 || (tx != 4 && self.lease == Lease::Reserved) {
            return;
        }
        let mut candidate = *self;
        if tx == 4 {
            if self.marks < 20 || self.seals == 0 || self.charms != 0 {
                return;
            }
            candidate.marks -= 20;
            candidate.seals -= 1;
            candidate.charms += 1;
        } else {
            if self.herbs < 2 {
                return;
            }
            candidate.herbs -= 2;
            if self.pearls == 0 {
                return;
            }
            candidate.pearls -= 1;
            candidate.tonics += 1;
        }
        candidate.receipts |= tx;
        candidate.version += 1;
        if !fail {
            *self = candidate;
        }
    }
}

impl Model for Economy {
    type State = Sheet;
    type Action = Action;

    fn init_states(&self) -> Vec<Sheet> {
        vec![Sheet {
            slots: [0; 12],
            version: 0,
            stale_write: false,
            lease: Lease::Idle,
            busy_write: false,
            marks: 40,
            seals: 2,
            herbs: 6,
            pearls: 2,
            tonics: 0,
            charms: 0,
            receipts: 0,
            bad_rollback: false,
        }]
    }

    fn actions(&self, s: &Sheet, out: &mut Vec<Action>) {
        out.push(if s.lease == Lease::Reserved {
            Action::Retire
        } else {
            Action::Reserve
        });
        // Three successful gear changes, in any order with three orders.
        if s.version - s.tonics - s.charms < 3 {
            for (slot, items) in ITEMS.iter().enumerate() {
                for &item in items.iter().chain(&[0]) {
                    for expected in [s.version, s.version.saturating_sub(1)] {
                        out.push(Action::Equip {
                            slot,
                            item,
                            expected,
                        });
                    }
                }
            }
        }
        for tx in [1, 2, 4, 8] {
            for fail in [false, true] {
                out.push(Action::Craft { tx, fail });
            }
        }
    }

    fn next_state(&self, s: &Sheet, a: Action) -> Option<Sheet> {
        let mut t = *s;
        match a {
            Action::Reserve => t.lease = Lease::Reserved,
            Action::Retire => t.lease = Lease::Idle,
            Action::Equip {
                slot,
                item,
                expected,
            } => {
                t.equip(slot, item, expected);
                t.stale_write |= expected != s.version && t != *s;
            }
            Action::Craft { tx, fail } => {
                t.craft(tx, fail);
                t.bad_rollback |=
                    (fail || s.receipts & tx != 0 || (tx != 4 && s.pearls == 0)) && t != *s;
            }
        }
        // require_idle covers equipment and workshop orders. The altar has
        // its own receipt namespace and does not check the reservation.
        t.busy_write |= s.lease == Lease::Reserved
            && matches!(
                a,
                Action::Equip { .. } | Action::Craft { tx: 1 | 2 | 8, .. }
            )
            && t != *s;
        (t != *s).then_some(t)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("relic_and_epic_cap_enforced", |_, s: &Sheet| {
                let gear = s.slots;
                !(gear.contains(&35) && gear.contains(&47)
                    || gear.contains(&36) && gear.contains(&48))
            }),
            Property::always("two_hand_and_ring_exclusivity", |_, s: &Sheet| {
                (s.slots[2] != 8 || s.slots[3] == 0)
                    && (s.slots[8] == 0 || s.slots[8] != s.slots[9])
                    && s.slots[11] == 0
            }),
            Property::always("reserved_build_is_read_only", |_, s: &Sheet| !s.busy_write),
            Property::always("version_conflict_is_read_only", |_, s: &Sheet| {
                !s.stale_write
            }),
            Property::always("conservation_and_no_double_craft", |_, s: &Sheet| {
                !s.bad_rollback
                    && u32::from(s.tonics) == (s.receipts & 0b1011).count_ones()
                    && s.charms == u8::from(s.receipts & 4 != 0)
                    && s.herbs + 2 * s.tonics == 6
                    && s.pearls + s.tonics == 2
                    && s.marks + 20 * s.charms == 40
                    && s.seals + s.charms == 2
            }),
            Property::sometimes("both_grades_and_both_recipes", |_, s: &Sheet| {
                s.slots[4] == 35 && s.slots[8] == 36 && s.tonics == 2 && s.charms == 1
            }),
        ]
    }
}

impl StatechartView for Economy {
    const NAME: &'static str = "paperdoll_craft_economy";
    fn bounds(&self) -> String {
        "12 slots, 13 gear IDs, three gear commits, three tonic IDs, one altar ID, repeated failures/retries".into()
    }
    fn state(s: &Sheet) -> &'static str {
        match (s.tonics > 0, s.charms > 0) {
            (false, false) if s.version == 0 => "EmptyLoadout",
            (false, false) => "EquipmentUpdated",
            (true, false) => "WorkshopPaid",
            (false, true) => "AltarPaid",
            (true, true) => "BothPaid",
        }
    }
    fn step(a: Action) -> &'static str {
        match a {
            Action::Reserve => "reserve battle",
            Action::Retire => "retire battle",
            Action::Equip { .. } => "change equipment",
            Action::Craft { tx: 4, .. } => "forge charm",
            Action::Craft { .. } => "craft tonic",
        }
    }
}
