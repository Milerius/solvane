//! One fixed instance array, compacted before the draw. Slot numbers remain
//! stable when combat culls neighbours, so their animation phases never jump.
use super::{Mat4, State, Vec3, position};
use bevy_math::Vec2;

const CAPACITY: usize = 128;
const COMBAT: usize = 32;
// Slots that sit still on a flame.
const HALOS: usize = 12;

// Include both the footprint on the ground and its projection through the
// camera. A tall particle in front of the board can still obscure a tile.
struct Board {
    vp: Mat4,
    extent: Vec2,
    low: Vec2,
    high: Vec2,
}

impl Board {
    fn new(vp: Mat4, center: Vec3, heights: [f32; 2]) -> Self {
        let extent = Vec2::new(vp.row(0).truncate().length(), vp.row(1).truncate().length());
        let mut low = Vec2::splat(f32::INFINITY);
        let mut high = -low;
        for x in [-6.5, 6.5] {
            for z in [-6.5, 6.5] {
                for y in [heights[0], heights[1] + 0.6] {
                    let p = vp * Vec3::new(center.x + x, y, center.z + z).extend(1.);
                    if p.w <= 0. {
                        return Self {
                            vp,
                            extent,
                            low: -Vec2::ONE,
                            high: Vec2::ONE,
                        };
                    }
                    let ndc = p.truncate().truncate() / p.w;
                    low = low.min(ndc);
                    high = high.max(ndc);
                }
            }
        }
        Self {
            vp,
            extent,
            low,
            high,
        }
    }

    fn clear(&self, pos: Vec3, radius: f32) -> bool {
        let p = self.vp * pos.extend(1.);
        if p.w <= radius {
            return false;
        }
        let ndc = p.truncate().truncate() / p.w;
        let pad = (self.extent + ndc.abs()) * (radius / (p.w - radius));
        (ndc + pad).cmplt(self.low).any() || (ndc - pad).cmpgt(self.high).any()
    }
}

pub struct Pool {
    pub(super) crowns: Vec<Vec3>,
    // Stable slot coordinates, independent of the compacted GPU prefix.
    sine: [f32; CAPACITY],
    cosine: [f32; CAPACITY],
    cards: [[f32; 4]; CAPACITY],
    count: usize,
    // Flames nearest to the view, chosen once per frame.
    lit: [Vec3; HALOS],
}

impl Default for Pool {
    fn default() -> Self {
        let mut sine = [0.; CAPACITY];
        let mut cosine = [0.; CAPACITY];
        for ((s, c), slot) in sine.iter_mut().zip(&mut cosine).zip(0_u16..) {
            (*s, *c) = (f32::from(slot) * 2.399_963).sin_cos();
        }
        Self {
            sine,
            cosine,
            crowns: vec![],
            cards: [[0.; 4]; CAPACITY],
            count: 0,
            lit: [Vec3::ZERO; HALOS],
        }
    }
}

impl Pool {
    fn reactions(&mut self, s: &State, t: f32) {
        let island = crate::zone_view::island(s.zone.space);
        // Share the instanced draw. Dynamic cards displace the last ambient
        // motes, and never reach the board's projected exclusion region.
        if island {
            let hero = s.hero.local.pos;
            let court = if hero.z > 25. {
                Vec3::new(-64., 8., 44.)
            } else {
                Vec3::new(-50., 6., -49.)
            };
            let fade = ((8. - court.distance(hero)) / 3.).clamp(0., 1.);
            if fade > 0. {
                for (i, (x, z)) in
                    (128_u16..).zip([(-3.2, 0.6), (-1.75, 0.3), (1.2, -1.7), (3.7, 1.3)])
                {
                    let p = court + Vec3::new(x + 0.41 * (t * 0.28 + x).sin(), 0., z);
                    self.cards[self.count] = p.extend(f32::from(i) + 0.99 * fade).to_array();
                    self.count += 1;
                }
            }
        }
        for track in s.zone.prints.iter().filter(|p| p.remaining > 0.) {
            let age = 0.86 - track.remaining;
            let p = track.pos;
            if track.dust && age < 0.39 {
                self.cards[self.count] = p.extend(132. + age / 0.39 * 0.999).to_array();
                self.count += 1;
            }
            let leaves = if island {
                self.crowns
                    .iter()
                    .any(|&root| root.distance_squared(p) < 14.)
            } else {
                crate::zone_view::mainland(s.zone.space) && super::hero::under_tree(p)
            };
            if leaves {
                for i in 0..3_u16 {
                    let seed = 2.4 * f32::from(i) + p.x + p.z;
                    let angle = seed + age * 2.7;
                    let drift = Vec3::new(
                        angle.sin() * 0.43,
                        1.31 - 1.08 * age + 0.18 * seed.sin(),
                        angle.cos() * 0.41,
                    );
                    let slot = if island { 133. } else { 136. };
                    self.cards[self.count] = (p + drift)
                        .extend(slot + f32::from(i) + age / 0.86 * 0.999)
                        .to_array();
                    self.count += 1;
                }
            }
        }
    }

    pub fn fill(&mut self, s: &State, vp: Mat4, time: f32, heights: [f32; 2]) -> &[[f32; 4]] {
        self.count = 0;
        let combat = s.combat.battle.is_some();
        if s.hero.preview.is_some() || (combat && s.combat.tactics.tactical()) {
            return &[];
        }
        let board = s
            .combat
            .battle
            .as_ref()
            .map(|b| Board::new(vp, position(b.origin) + Vec3::new(6., 0., 6.), heights));
        let cap = if combat { COMBAT } else { CAPACITY };
        let t = if s.ui.reduced_motion { 0. } else { time };
        if !combat && !s.ui.reduced_motion && s.dungeon().is_none() {
            self.reactions(s, t);
        }
        self.lit = super::environment::nearest(s.camera.target, s.zone.view.lamps.iter().copied());
        // Interleave the six families for the smaller combat budget.
        'slots: for i in 0..40_u16 {
            for (start, count) in [(0, 40), (40, 24), (64, 24), (88, 24), (112, 8), (120, 8)] {
                if self.count == cap {
                    break 'slots;
                }
                if i >= count {
                    continue;
                }
                let slot = i + start;
                let Some((pos, age, radius)) = self.particle(s, t, slot) else {
                    continue;
                };
                if let Some(board) = &board
                    && (!s.outside_arena(pos, radius) || !board.clear(pos, radius))
                {
                    continue;
                }
                self.cards[self.count] = pos.extend(f32::from(slot) + age * 0.999).to_array();
                self.count += 1;
            }
        }
        &self.cards[..self.count]
    }
}

fn fixture(s: &State, lit: &[Vec3; HALOS], i: usize) -> Option<Vec3> {
    if s.dungeon().is_some() {
        // Keep the patrol walk and adjacent landings lit from the same sockets.
        let z = s.camera.target.z;
        let start = if z < -29. {
            10
        } else if z < -9. {
            4
        } else {
            0
        };
        return Some(super::environment::brazier(start + i % 12));
    }
    Some(lit[i % lit.len()]).filter(|lamp| lamp.y > super::environment::UNLIT)
}
fn lamp_particle(
    s: &State,
    lit: &[Vec3; HALOS],
    i: usize,
    seed: f32,
    sine: f32,
    phase: f32,
    t: f32,
) -> Option<(Vec3, f32, f32)> {
    let lamp = || fixture(s, lit, i);
    if i < HALOS {
        return Some((lamp()?, 0., 0.75));
    }
    let age = (seed + 0.55 * t).fract();
    let drift = Vec3::new(0.27 * sine + age * 0.23, age * 1.43, 0.22 * phase.cos());
    let fire = if s.dungeon().is_some() {
        lamp()
    } else {
        s.zone.view.hearth.or_else(lamp)
    };
    Some((fire? + drift, age, 0.13))
}

// CPU bounds include the corners of each rotating sprite in fx.vert.
impl Pool {
    fn particle(&self, s: &State, t: f32, slot: u16) -> Option<(Vec3, f32, f32)> {
        let preset = &s.zone.view;
        let seed = f32::from(slot) * 2.399_963;
        let center = s.hero.local.pos;
        let index = usize::from(slot);
        let (sin, cos) = (self.sine[index], self.cosine[index]);
        let phase = seed + t * (0.32 + 0.11 * cos);
        let dungeon = s.dungeon().is_some();
        if dungeon && slot >= 64 && !(88..112).contains(&slot) {
            return None;
        }
        if crate::zone_view::interior(s.zone.space) && !(88..112).contains(&slot) {
            return None;
        }
        match slot {
            0..64 => {
                let age = (seed + t * (0.115 + 0.024 * cos)).fract();
                let height = if slot < 40 {
                    1.4 + 0.89 * phase.sin() + 0.46 * sin
                } else if dungeon {
                    0.18 + 4.6 * age
                } else {
                    4.6 * (1. - age) + 0.1 * (phase * 3.).sin()
                };
                // Wrap in world space, never attaching the motes to camera motion.
                let span = if s.combat.battle.is_some() { 26. } else { 13. };
                let wrap = |x: f32| (x + span * 0.5).rem_euclid(span) - span * 0.5;
                let x = wrap(13.1 * cos + phase.cos() + 0.26 * t - center.x);
                let z = wrap(19.2 * sin + phase.sin() + 0.13 * t - center.z);
                Some((center + Vec3::new(x, height, z), age, 0.22))
            }
            64..88 => {
                let lip = *preset.falls.iter().cycle().nth(index - 64)?;
                let age = (seed + 0.39 * t).fract();
                if preset.has_cloud_sea {
                    let drift = Vec3::new(
                        1.93 * sin + age * 0.68,
                        age * 2.07 - 0.18,
                        1.56 * cos + 0.38 * phase.sin(),
                    );
                    // Spray at the lip and a second bank rising beside the free fall.
                    let shoulder = if index < 76 {
                        Vec3::ZERO
                    } else if lip.x < -60. {
                        Vec3::new(-1.93, -5., 0.)
                    } else {
                        Vec3::new(0., -5., 1.93)
                    };
                    return Some((lip + drift + shoulder, age, 1.65));
                }
                let drift = Vec3::new(
                    0.7 * sin + age * 0.65,
                    0.27 + age * 0.82,
                    0.51 * cos + 0.24 * phase.sin(),
                );
                Some((lip + drift, age, 1.32))
            }
            88..112 => lamp_particle(s, &self.lit, index - 88, seed, sin, phase, t),
            112..120 if preset.has_cloud_sea => None,
            112..120 => {
                let a = 2.2 * phase;
                let offset = Vec3::new(
                    5. * sin + a.cos(),
                    1. + 0.3 * (a * 2.6).sin(),
                    4.7 * cos + 0.83 * (1.7 * a).sin(),
                );
                Some((center + offset, 0., 0.26))
            }
            _ => {
                let (pos, left) = s.zone.splashes[index - 120];
                if left <= 0. || s.ui.reduced_motion {
                    return None;
                }
                Some((
                    crate::zone_view::ripple_anchor(s.zone.space, pos) + Vec3::Y * 0.035,
                    1. - left / 0.62,
                    0.57,
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Reply,
        world_state::tests::{encounter, joined},
    };

    #[test]
    fn all_six_exploration_allowances_fit_in_one_draw() {
        let (mut client, _) = joined();
        client.state_mut().zone.splashes = [(Vec3::ZERO, 0.4); 8];
        let mut pool = Pool::default();
        let s = client.state();
        let cards = pool.fill(&s, s.camera.view_proj(1.6), 1., [0.; 2]);
        assert_eq!(cards.len(), 128);
        for (start, end) in [
            (0., 40.),
            (40., 64.),
            (64., 88.),
            (88., 112.),
            (112., 120.),
            (120., 128.),
        ] {
            let count = cards
                .iter()
                .filter(|v| (start..end).contains(&v[3]))
                .count();
            assert_eq!(f32::from(u16::try_from(count).unwrap()), end - start);
        }
    }

    #[test]
    fn every_province_lights_its_own_nearest_lanterns() {
        for group in &sim_core::LANTERN_POSITIONS[..3] {
            let (mut client, _) = joined();
            let lamp = position(group[group.len() / 2]);
            client.state_mut().camera.target = lamp;
            let mut pool = Pool::default();
            let s = client.state();
            let cards = pool.fill(&s, s.camera.view_proj(1.6), 1., [0.; 2]);
            // Slots 88 through 99 hold still on a flame.
            let halo = |c: &&[f32; 4]| (88. ..100.).contains(&c[3]);
            assert_eq!(cards.iter().filter(halo).count(), 12);
            assert!(
                cards
                    .iter()
                    .filter(halo)
                    .any(|c| Vec3::new(c[0], c[1], c[2]) == lamp)
            );
        }
    }

    #[test]
    fn both_spines_trade_outdoor_particles_for_rising_embers() {
        let pool = Pool::default();
        for mob in [sim_core::BELFRY_DUNGEON, sim_core::SILENT_CRYPT] {
            let (mut client, _) = joined();
            let mut battle = encounter();
            battle.mob_id = mob;
            client.receive(Reply::BattleUpdate(Some(battle)), 0);
            let s = client.state();
            assert_eq!(super::super::environment::climate(&s)[3], 2.);
            for slot in 40..128 {
                let sample = pool.particle(&s, 1., slot);
                if slot < 64 {
                    let (p, age, _) = sample.unwrap();
                    assert!((p.y - s.hero.local.pos.y - 0.18 - 4.6 * age).abs() < 0.0001);
                } else {
                    assert_eq!(sample.is_some(), (88..112).contains(&slot));
                }
            }
        }
    }

    #[test]
    fn combat_rejects_ground_and_projected_overlap_and_tactical_hides_all() {
        let (mut client, _) = joined();
        let battle = encounter();
        let center = position(battle.origin) + Vec3::new(6., 0., 6.);
        client.receive(Reply::BattleUpdate(Some(battle)), 0);
        let mut pool = Pool::default();
        let mut peak = 0;
        for tick in 0..80_u16 {
            client.frame(0.1);
            let s = client.state();
            let vp = s.camera.view_proj(1.6);
            let board = Board::new(vp, center, [-0.5, 1.5]);
            assert!(!board.clear(center.lerp(s.camera.eye(), 0.6), 0.3));
            let cards = pool.fill(&s, vp, f32::from(tick), [-0.5, 1.5]);
            peak = peak.max(cards.len());
            assert!(cards.len() <= 32);
            for &card in cards {
                let p = Vec3::from_array([card[0], card[1], card[2]]);
                let d = p - center;
                assert!(d.x.abs().max(d.z.abs()) > 6.5);
                let ndc = vp.project_point3(p).truncate();
                assert!(ndc.cmplt(board.low).any() || ndc.cmpgt(board.high).any());
            }
        }
        assert_eq!(peak, 32);
        for _ in 0..2 {
            client.state_mut().combat.tactics.cycle_tactical();
        }
        let s = client.state();
        assert_eq!(pool.fill(&s, s.camera.view_proj(1.6), 3., [0.; 2]).len(), 0);
    }

    #[test]
    fn reduced_motion_freezes_the_pool_and_omits_water_rings() {
        let (mut client, _) = joined();
        client.state_mut().ui.reduced_motion = true;
        client.state_mut().zone.splashes[0] = (Vec3::ZERO, 0.24);
        let s = client.state();
        let vp = s.camera.view_proj(1.6);
        let mut pool = Pool::default();
        let first = pool.fill(&s, vp, 0., [0.; 2]).to_vec();
        assert_eq!(first.len(), 120);
        assert_eq!(pool.fill(&s, vp, 55., [0.; 2]), first);
    }
}

#[test]
fn simultaneous_beams_blossoms_dust_and_rings_fit_the_existing_draw() {
    use crate::{
        Reply,
        world_state::{
            Footprint,
            tests::{encounter, joined},
        },
        zone_view::{ISLE, view},
    };
    let (mut client, _) = joined();
    let mut pool = Pool::default();
    {
        let mut s = client.state_mut();
        s.zone.space = ISLE;
        s.zone.view = view(ISLE);
        let pos = Vec3::new(-50., 6., -49.);
        pool.crowns.push(pos);
        s.hero.local.pos = pos;
        s.zone.prints = [Footprint {
            pos,
            remaining: 0.73,
            dust: true,
        }; 4];
        s.zone.splashes = [(Vec3::new(-46., 5., -1.25), 0.38); 8];
        let cards = pool.fill(&s.view(), s.camera.view_proj(1.6), 1., [0.; 2]);
        assert_eq!(cards.len(), 128);
        let count =
            |range: std::ops::Range<f32>| cards.iter().filter(|v| range.contains(&v[3])).count();
        assert_eq!(count(128.0..132.), 4);
        assert_eq!(count(132.0..133.), 4);
        assert_eq!(count(133.0..136.), 12);
        assert_eq!(count(120.0..128.), 8);
        let ripple = cards.iter().find(|c| (120.0..128.).contains(&c[3]));
        assert!(ripple.is_some_and(|p| p[2] < -1.5 && (p[1] - 4.645).abs() < 0.001));
    }
    client.receive(Reply::BattleUpdate(Some(encounter())), 0);
    for tactical in [false, true] {
        for _ in 0..2 * usize::from(tactical) {
            client.state_mut().combat.tactics.cycle_tactical();
        }
        let s = client.state();
        let cards = pool.fill(&s, s.camera.view_proj(1.6), 1., [0.; 2]);
        assert!(cards.len() <= if tactical { 0 } else { 32 });
        assert!(cards.iter().all(|v| v[3] < 128.));
    }
}
