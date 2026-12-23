//! Screen anchors of everything that floats over the open world: fights with a
//! free seat and dressed players. The page owns the words, art and buttons.
use super::{
    Game,
    hud::head_pixel,
    world_state::{State, position},
};
use bevy_math::{Mat4, Vec3};
use std::fmt::Write;
use wasm_bindgen::prelude::wasm_bindgen;

/// Nearest dressed players that get a plate. A market crowd stays readable.
const PLATES: usize = 12;
const PLATE_REACH_M: f32 = 26.;
/// Clear of the pack's heads, so its bodies stay clickable.
const FIGHT_LIFT_M: f32 = 1.6;
/// The seat adds about half a metre to a hero's height.
const SADDLE_M: f32 = 0.55;

/// Projection and size of the world canvas in CSS pixels.
pub(super) struct Lens(pub Mat4, pub i32, pub i32);

/// CSS pixels, unlike the scaled drawing buffer.
pub(super) fn size(canvas: &web_sys::HtmlCanvasElement) -> (i32, i32) {
    (canvas.client_width(), canvas.client_height())
}

impl Lens {
    #[expect(
        clippy::cast_precision_loss,
        reason = "Canvas dimensions fit in 24 bits"
    )]
    pub(super) fn new(s: &State, (w, h): (i32, i32)) -> Self {
        Self(s.camera.view_proj(w as f32 / h.max(1) as f32), w, h)
    }

    pub(super) fn head(&self, feet: Vec3) -> Option<(i32, i32)> {
        head_pixel(self.0, feet, self.1, self.2)
    }
}

fn fights(s: &State, lens: &Lens) -> Vec<i32> {
    let mut out = vec![];
    for m in &s.combat.mobs {
        // An engaged pack is challengeable only while a seat is still open.
        if m.in_combat
            && sim_core::public_mob(m.id)
            && s.challengeable(m)
            && let Some((x, y)) = lens.head(position(m.pos) + Vec3::Y * FIGHT_LIFT_M)
        {
            out.extend([
                m.id.into(),
                x,
                y,
                m.pack.seats.into(),
                m.pack.ticks_left.into(),
            ]);
        }
    }
    out
}

fn dressed(s: &State, lens: &Lens) -> String {
    let mut rows = String::new();
    if s.combat.battle.is_some() || s.hero.preview.is_some() {
        return rows;
    }
    let here = &s.hero.local;
    let mut near: Vec<_> = s
        .heroes()
        .filter(|h| h.id != here.id && !h.regalia.is_empty())
        .map(|h| (h.pos.distance_squared(here.pos), h))
        .filter(|(d, _)| *d < PLATE_REACH_M * PLATE_REACH_M)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, h) in near.into_iter().take(PLATES) {
        let lift = if h.ride.active().is_some() {
            SADDLE_M
        } else {
            0.
        };
        if let Some((x, y)) = lens.head(h.pos + Vec3::Y * lift) {
            let worn = h.regalia;
            let _ = writeln!(
                rows,
                "{} {x} {y} {} {} {}",
                h.id.0, worn.ornament, worn.title, h.name
            );
        }
    }
    rows
}

#[wasm_bindgen]
impl Game {
    /// Pack, head point, taken seats and ticks left for every open-world fight
    /// that would still accept this hero.
    pub fn fight_bubbles(&self) -> Vec<i32> {
        let app = self.app();
        let s = app.world.state();
        fights(&s, &Lens::new(&s, size(&app.hud.canvas)))
    }

    /// One line per dressed player nearby, nearest first: stable ID, head
    /// point, ornament code, title code and the name, which may hold spaces.
    pub fn peer_plates(&self) -> String {
        let app = self.app();
        let s = app.world.state();
        dressed(&s, &Lens::new(&s, size(&app.hud.canvas)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_state::tests::{encounter, joined, snapshot_tick};
    use kernel::{CharId, mount::Mount, regalia::Regalia};

    const SIZE: (i32, i32) = (1280, 720);

    #[test]
    fn only_fights_with_a_free_seat_get_a_bubble() {
        let (mut client, _) = joined();
        let mut s = client.state_mut();
        let mut mob = sim_core::CombatRoom::default().mobs()[0];
        mob.pack.seats = 1;
        mob.pack.ticks_left = 270;
        s.hero.local.pos = position(mob.pos);
        s.camera.target = position(mob.pos);
        let row = |s: &State| fights(s, &Lens::new(s, SIZE));
        for (in_combat, joinable, shown) in [
            (false, false, false), // roaming
            (true, true, true),    // placement with a free seat
            (true, false, false),  // full, closed or already fighting
        ] {
            mob.in_combat = in_combat;
            mob.joinable = joinable;
            s.combat.mobs = vec![mob];
            assert_eq!(!row(&s.view()).is_empty(), shown);
        }
        mob.joinable = true;
        s.combat.mobs = vec![mob];
        let open = row(&s.view());
        assert_eq!((open[0], open[3], open[4]), (0, 1, 270));
        assert!((0..1280).contains(&open[1]) && (0..720).contains(&open[2]));
        // The bubble hangs above the bodies it belongs to.
        let head = Lens::new(&s.view(), SIZE).head(position(mob.pos));
        assert!(head.is_some_and(|(_, y)| y > open[2] + 20));
        s.net.online = false;
        assert_eq!(row(&s.view()), []);
        s.net.online = true;
        s.combat.battle = Some(encounter());
        assert_eq!(row(&s.view()), []);
    }

    #[test]
    fn a_plate_follows_each_dressed_neighbor_and_hides_in_combat() {
        let (mut client, me) = joined();
        let worn = Regalia {
            ornament: 2,
            title: 9,
        };
        let peer = |id: u64, dx: i32, regalia, name: &str| proto::WorldPeerState {
            char_id: CharId(id),
            name: name.into(),
            regalia,
            pos: kernel::WorldPos {
                x_mm: me.pos.x_mm + dx,
                ..me.pos
            },
            ..me.clone()
        };
        let mut own = me.clone();
        own.regalia = worn;
        let far = peer(u64::MAX, 3000, worn, "Ada of the Long Road");
        let players = vec![
            own,
            far.clone(),
            peer(7, 1000, Regalia { title: 0, ..worn }, "Bo"),
            peer(8, 2000, Regalia::default(), "Plain"),
            peer(9, 40_000, worn, "Distant"),
        ];
        snapshot_tick(&mut client, players.clone(), 1, 1);
        let rows = |s: &State| dressed(s, &Lens::new(s, SIZE));
        let text = rows(&client.state());
        let lines: Vec<Vec<&str>> = text.lines().map(|l| l.splitn(6, ' ').collect()).collect();
        assert_eq!(lines.len(), 2, "{text}");
        assert_eq!((lines[0][0], lines[0][3], lines[0][4]), ("7", "2", "0"));
        assert_eq!(lines[1][0], u64::MAX.to_string());
        assert_eq!(lines[1][3..], ["2", "9", "Ada of the Long Road"]);
        // A change of regalia alone reaches the drawn pose, and riders sit higher.
        let height = |s: &State| -> Option<i32> { rows(s).split(' ').nth(2)?.parse().ok() };
        let mut rider = players[2].clone();
        rider.regalia.title = 4;
        snapshot_tick(&mut client, vec![me.clone(), rider.clone()], 2, 2);
        assert!(rows(&client.state()).contains(" 2 4 Bo"));
        let ground = height(&client.state());
        rider.ride.mount = Some(Mount::SunStrider);
        rider.ride.mounted = true;
        snapshot_tick(&mut client, vec![me, rider], 3, 3);
        assert!(height(&client.state()) < ground);
        // Also for neighbors outside the arena, whose bodies stay visible.
        let mut battle = encounter();
        battle.origin.x_mm += 60_000;
        client.state_mut().combat.battle = Some(battle);
        assert_eq!(client.state().heroes().count(), 2);
        assert_eq!(rows(&client.state()), "");
    }

    #[test]
    fn a_crowd_shows_only_its_nearest_plates() {
        let (mut client, me) = joined();
        let mut players = vec![me.clone()];
        players.extend((0..40).map(|i: i32| proto::WorldPeerState {
            char_id: CharId(u64::from(i.unsigned_abs()) + 100),
            regalia: Regalia {
                ornament: 1,
                title: 0,
            },
            pos: kernel::WorldPos {
                x_mm: me.pos.x_mm + 100 * (40 - i),
                ..me.pos
            },
            ..me.clone()
        }));
        snapshot_tick(&mut client, players, 1, 1);
        let s = client.state();
        let text = dressed(&s, &Lens::new(&s, SIZE));
        assert_eq!(text.lines().count(), PLATES);
        assert!(text.starts_with("139 "), "{text}");
    }
}
