//! Parallel position columns. Their indices are the IDs of the corresponding
//! draw descriptors. A visibility reject never has to read a model matrix.
use super::Vec3;

#[derive(Default)]
pub(super) struct Positions {
    xs: Vec<f32>,
    ys: Vec<f32>,
    zs: Vec<f32>,
}

impl Positions {
    pub fn new(count: usize) -> Self {
        Self {
            xs: Vec::with_capacity(count),
            ys: Vec::with_capacity(count),
            zs: Vec::with_capacity(count),
        }
    }

    pub fn push(&mut self, p: Vec3) {
        self.xs.push(p.x);
        self.ys.push(p.y);
        self.zs.push(p.z);
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = Vec3> + '_ {
        self.xs
            .iter()
            .zip(&self.ys)
            .zip(&self.zs)
            .map(|((&x, &y), &z)| Vec3::new(x, y, z))
    }

    pub fn clear(&mut self) {
        self.xs.clear();
        self.ys.clear();
        self.zs.clear();
    }
}

// Reserve the visible party and crowd together. This is a starting capacity,
// never a cap on additional actors in a larger snapshot.
pub(super) const HEROES: usize = 64;
pub(super) const PATROLS: usize = sim_core::dawnbreak_map::MONSTER_PATROL_ANCHORS.len() + 2;

#[cfg(test)]
mod tests;
