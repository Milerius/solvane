use super::{Hud, JsResult, SkiffPhase, State, Vec3, Write, position, translate};
impl Hud {
    pub(super) fn travel(&self, s: &State, buf: &mut String) -> JsResult {
        let phase = match s.zone.skiff.snapshot.phase {
            SkiffPhase::DockedSolmere => "skiff_docked_solmere",
            SkiffPhase::DockedAethelwood => "skiff_docked_aethelwood",
            _ => "skiff_sailing",
        };
        self.text("phase", translate(s.ui.locale, phase))?;
        let ids = [
            ["status0", "row0", "warp0", "stone0"],
            ["status1", "row1", "warp1", "stone1"],
            ["status2", "row2", "warp2", "stone2"],
        ];
        for ((region, p), [status, row, warp, stone]) in sim_core::WAYSTONES.into_iter().zip(ids) {
            let attuned = s.zone.mask & region.bit() != 0;
            let here = s.zone.region == region && !crate::zone_view::island(s.zone.space);
            let key = if here {
                "region_status_here"
            } else if attuned {
                "region_status_attuned"
            } else {
                "region_status_explore"
            };
            self.text(status, translate(s.ui.locale, key))?;
            self.class(row, if here { "here" } else { "" })?;
            self.visible(warp, s.can_warp(region))?;
            self.attr(stone, "class", if attuned { "lit" } else { "locked" })?;
            self.attr(
                stone,
                "transform",
                pin(buf, position(p), 0., crate::zone_view::MAINLAND),
            )?;
        }
        let inside = crate::zone_view::interior(s.zone.space);
        self.attr(
            "room",
            "visibility",
            if inside { "visible" } else { "hidden" },
        )?;
        self.markers(s)
    }

    pub fn markers(&self, s: &State) -> JsResult {
        let mut buf = String::new();
        self.attr(
            "boat",
            "transform",
            pin(
                &mut buf,
                s.zone.skiff.pos,
                s.zone.skiff.yaw,
                crate::zone_view::MAINLAND,
            ),
        )?;
        if crate::zone_view::island(s.zone.space) {
            for (id, pos, _, _) in s.residents() {
                let key = sim_core::dawnbreak_map::NPCS[usize::from(id)].key;
                if let Some(pin_el) = self.document.get_element_by_id(key) {
                    let transform = pin(&mut buf, pos, std::f32::consts::PI, s.zone.space);
                    if pin_el.get_attribute("transform").as_deref() != Some(transform) {
                        pin_el.set_attribute("transform", transform)?;
                    }
                }
            }
        }
        self.attr(
            "player",
            "transform",
            pin(&mut buf, s.hero.local.pos, s.hero.local.yaw, s.zone.space),
        )
    }

    pub fn regions(&self, open: bool) -> JsResult {
        for id in ["regions", "map-view"] {
            self.attr(id, "aria-expanded", if open { "true" } else { "false" })?;
        }
        self.element("map")?
            .set_class_name(if open { "visible" } else { "" });
        Ok(())
    }
}
// North is -Z. World positions use tenths of a viewBox unit to keep
// subpixel motion without linking a floating-point formatter in WASM.
#[expect(
    clippy::cast_possible_truncation,
    reason = "Continent and room fit within 1680 by 1480 units"
)]
pub(super) fn pin(buf: &mut String, pos: Vec3, yaw: f32, space: kernel::SpaceId) -> &str {
    let (x, y, k) = crate::zone_view::projection(space);
    let px = (x + pos.x * k).round() as i32;
    let py = (y + pos.z * k).round() as i32;
    let angle = 180 - yaw.to_degrees().round() as i32;
    buf.clear();
    let _ = write!(buf, "translate({px} {py}) rotate({angle})");
    buf
}
