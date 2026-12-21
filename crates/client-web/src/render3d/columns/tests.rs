use super::*;
use crate::{
    camera::{Camera, Frustum},
    glb,
};
use bevy_math::Mat4;
use std::{hint::black_box, time::Instant};

// Keep the original Gribb-Hartmann calculation as an independent oracle.
fn legacy(vp: Mat4, center: Vec3, radius: f32) -> bool {
    let rows = vp.transpose();
    let w = rows.w_axis;
    let point = center.extend(1.);
    [rows.x_axis, rows.y_axis, rows.z_axis]
        .into_iter()
        .all(|axis| {
            [w + axis, w - axis].into_iter().all(|plane| {
                let unit = plane / plane.truncate().length();
                unit.dot(point) >= -radius
            })
        })
}

fn sample(mut pass: impl FnMut() -> usize) -> u128 {
    let start = Instant::now();
    for _ in 0..128 {
        black_box(pass());
    }
    start.elapsed().as_nanos() / 128
}

#[test]
fn columns_match_original_clip_planes_and_visit_only_xyz() -> Result<(), &'static str> {
    let forest = glb::load(
        include_bytes!("../../../../../assets/runtime/dawnbreak_v2_foliage.glb"),
        glb::Layout::Botanical,
    )?;
    let roots: Vec<_> = forest
        .placements
        .iter()
        .map(|&id| forest.nodes[id].transform)
        .collect();
    let mut hot = Positions::new(roots.len());
    for m in &roots {
        hot.push(m.w_axis.truncate());
    }
    let first = roots.first().ok_or("missing botanical placements")?;
    assert_eq!(hot.iter().len(), roots.len());
    assert_eq!(size_of::<Mat4>(), 64);
    assert_eq!(3 * size_of::<f32>(), 12);
    let mut camera = Camera::new(first.w_axis.truncate());
    for i in 0..16_u8 {
        camera.yaw = f32::from(i) * 0.39;
        let vp = camera.view_proj(0.65 + 0.12 * f32::from(i));
        let view = Frustum::new(vp);
        for (m, p) in roots.iter().zip(hot.iter()) {
            assert_eq!(p, m.w_axis.truncate());
            for r in [0., 1.35, 6.08, 16.] {
                assert_eq!(legacy(vp, p, r), view.sphere(p, r));
            }
        }
    }
    let vp = camera.view_proj(1.6);
    let before = || {
        let vp = black_box(vp);
        black_box(&roots)
            .iter()
            .filter(|m| legacy(vp, m.w_axis.truncate(), 6.08))
            .count()
    };
    let cached = || {
        let view = Frustum::new(black_box(vp));
        black_box(&roots)
            .iter()
            .filter(|m| view.sphere(m.w_axis.truncate(), 6.08))
            .count()
    };
    let after = || {
        let view = Frustum::new(black_box(vp));
        black_box(&hot)
            .iter()
            .filter(|&p| view.sphere(p, 6.08))
            .count()
    };
    assert_eq!(before(), cached());
    assert_eq!(before(), after());
    // Wall time is diagnostic only. CI asserts the complete visibility mask.
    let mut timings = [(0, 0, 0); 5];
    for run in &mut timings {
        *run = (sample(before), sample(cached), sample(after));
    }
    eprintln!(
        "{} placements, {} visible, ns/pass (old, cached planes, cached planes + columns) {timings:?}",
        roots.len(),
        after()
    );
    let capacity = hot.xs.capacity();
    hot.clear();
    hot.push(Vec3::Y);
    assert_eq!(hot.iter().next(), Some(Vec3::Y));
    assert_eq!(hot.xs.capacity(), capacity);
    Ok(())
}
