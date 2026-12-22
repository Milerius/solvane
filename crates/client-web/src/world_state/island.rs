//! Share targets across scene picking and proximity interactions.
use super::{Poi, State, Vec3, WorldPos, position};
use sim_core::dawnbreak_map::{FIXTURES, NPCS, WORKSHOPS};

pub fn resident_site(id: u8) -> u8 {
    if id == 0 { 4 } else { 8 + id }
}

impl State<'_> {
    // Pick the visible actor, but route distant clicks to the fixed, walkable
    // approach point. A resident may be across the plaza by the time we arrive.
    pub fn island_sites(&self) -> impl Iterator<Item = (Poi, Vec3, bool, WorldPos)> {
        let here = self.hero.local.pos;
        // Match mainland talk reach at the rendered position. Every stop
        // stays within three meters of its map marker.
        let nearby = self.residents().map(move |(id, p, _, _)| {
            (
                Poi::Site(resident_site(id)),
                p,
                here.distance_squared(p) <= 9.,
                NPCS[usize::from(id)].pos,
            )
        });
        // One indexed range keeps a single adapter in the browser module.
        let stands = (0_u8..11).map(|i| {
            let n = usize::from(i);
            if let Some(site) = [5, 6, 7, 18].get(n) {
                (Poi::Site(*site), FIXTURES[n])
            } else {
                (Poi::Workshop(i - 4), WORKSHOPS[n - 4])
            }
        });
        nearby.chain(stands.map(move |(poi, stand)| {
            let p = position(stand.pos);
            let near = stand.contains(self.net.authoritative)
                && here.distance(p) <= f32::from(stand.radius_mm) * 0.001 + 0.001;
            (poi, p, near, stand.pos)
        }))
    }

    pub(super) fn island_nearby(&self) -> Option<(Poi, Vec3)> {
        self.island_sites()
            .filter(|s| s.2)
            .map(|(poi, p, _, _)| (poi, p))
            .min_by(|a, b| {
                a.1.distance_squared(self.hero.local.pos)
                    .total_cmp(&b.1.distance_squared(self.hero.local.pos))
            })
    }

    pub(super) fn island_interaction(&self) -> Option<Poi> {
        let harvest = self.harvest_target().and_then(|id| {
            let site = sim_core::DAWNBREAK_NODES.iter().find(|n| n.id == id)?;
            Some((Poi::Harvest(id), position(site.pos)))
        });
        let mob = self.challenge().and_then(|id| {
            let m = self.combat.mobs.iter().find(|m| m.id == id)?;
            let target = if id == sim_core::SILENT_CRYPT {
                Poi::Site(6)
            } else if m.joinable {
                Poi::Join(id)
            } else {
                Poi::Challenge(id)
            };
            Some((target, position(m.pos)))
        });
        [self.island_nearby(), harvest, mob]
            .into_iter()
            .flatten()
            .min_by(|a, b| {
                a.1.distance_squared(self.hero.local.pos)
                    .total_cmp(&b.1.distance_squared(self.hero.local.pos))
            })
            .map(|pair| pair.0)
    }
}
