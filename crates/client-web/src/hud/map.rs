use super::{Hud, Id, JsResult, SkiffPhase, State, Vec3, Write, position, translate};
use std::cell::{Cell, RefCell};
use web_sys::Element;

#[derive(Default)]
pub(super) struct Markers {
    stones: [Marker; 3],
    boat: Marker,
    player: Marker,
    residents: RefCell<[Option<(Element, Marker)>; sim_core::dawnbreak_map::NPCS.len()]>,
}

// Compare the rounded SVG coordinates before formatting or reading back a
// string across the JS boundary. A replaced resident gets a fresh marker.
#[derive(Default)]
struct Marker(Cell<Option<[i32; 3]>>);

impl Marker {
    fn place(&self, el: &Element, buf: &mut String, coords: [i32; 3]) -> JsResult {
        if self.0.get() != Some(coords) {
            el.set_attribute("transform", pin(buf, coords))?;
            self.0.set(Some(coords));
        }
        Ok(())
    }
}

impl Hud {
    pub(super) fn travel(&self, s: &State, buf: &mut String) -> JsResult {
        let phase = match s.zone.skiff.snapshot.phase {
            SkiffPhase::DockedSolmere => "skiff_docked_solmere",
            SkiffPhase::DockedAethelwood => "skiff_docked_aethelwood",
            _ => "skiff_sailing",
        };
        self.text(Id::Phase, translate(s.ui.locale, phase));
        let ids = [
            [Id::Status0, Id::Row0, Id::Warp0, Id::Stone0],
            [Id::Status1, Id::Row1, Id::Warp1, Id::Stone1],
            [Id::Status2, Id::Row2, Id::Warp2, Id::Stone2],
        ];
        for (((region, p), [status, row, warp, stone]), marker) in sim_core::WAYSTONES
            .into_iter()
            .zip(ids)
            .zip(&self.pins.stones)
        {
            let attuned = s.zone.mask & region.bit() != 0;
            let here = s.zone.region == region && !crate::zone_view::island(s.zone.space);
            let key = if here {
                "region_status_here"
            } else if attuned {
                "region_status_attuned"
            } else {
                "region_status_explore"
            };
            self.text(status, translate(s.ui.locale, key));
            self.class(row, if here { "here" } else { "" });
            self.visible(warp, s.can_warp(region))?;
            self.attr(stone, "class", if attuned { "lit" } else { "locked" })?;
            marker.place(
                self.node(stone),
                buf,
                project(position(p), 0., crate::zone_view::MAINLAND),
            )?;
        }
        let inside = crate::zone_view::interior(s.zone.space);
        self.attr(
            Id::Room,
            "visibility",
            if inside { "visible" } else { "hidden" },
        )?;
        self.update_markers(s, buf)
    }

    pub fn markers(&self, s: &State) -> JsResult {
        let mut buf = self.scratch.take();
        self.update_markers(s, &mut buf)?;
        self.scratch.set(buf);
        Ok(())
    }

    fn update_markers(&self, s: &State, buf: &mut String) -> JsResult {
        self.pins.boat.place(
            self.node(Id::Boat),
            buf,
            project(
                s.zone.skiff.pos,
                s.zone.skiff.yaw,
                crate::zone_view::MAINLAND,
            ),
        )?;
        if crate::zone_view::island(s.zone.space) {
            let mut pins = self.pins.residents.borrow_mut();
            for (id, pos, _, _) in s.residents() {
                let i = usize::from(id);
                let slot = &mut pins[i];
                if slot.as_ref().is_none_or(|(el, _)| !el.is_connected()) {
                    *slot = self
                        .document
                        .get_element_by_id(sim_core::dawnbreak_map::NPCS[i].key)
                        .map(|el| (el, Marker::default()));
                }
                if let Some((el, marker)) = slot {
                    marker.place(el, buf, project(pos, std::f32::consts::PI, s.zone.space))?;
                }
            }
        }
        self.pins.player.place(
            self.node(Id::Player),
            buf,
            project(s.hero.local.pos, s.hero.local.yaw, s.zone.space),
        )
    }

    pub fn regions(&self, open: bool) -> JsResult {
        for id in [Id::Regions, Id::MapView] {
            self.attr(id, "aria-expanded", if open { "true" } else { "false" })?;
        }
        self.class(Id::Map, if open { "visible" } else { "" });
        Ok(())
    }
}
// North is -Z. World positions use tenths of a viewBox unit to keep
// subpixel motion without linking a floating-point formatter in WASM.
#[expect(
    clippy::cast_possible_truncation,
    reason = "Continent and room fit within 1680 by 1480 units"
)]
pub(super) fn project(pos: Vec3, yaw: f32, space: kernel::SpaceId) -> [i32; 3] {
    let (x, y, k) = crate::zone_view::projection(space);
    let px = (x + pos.x * k).round() as i32;
    let py = (y + pos.z * k).round() as i32;
    let angle = 180 - yaw.to_degrees().round() as i32;
    [px, py, angle]
}

pub(super) fn pin(buf: &mut String, [px, py, angle]: [i32; 3]) -> &str {
    buf.clear();
    let _ = write!(buf, "translate({px} {py}) rotate({angle})");
    buf
}
