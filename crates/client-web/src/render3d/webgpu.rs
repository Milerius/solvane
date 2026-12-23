//! Narrow synchronous data plane. Async creation, validation scopes and loss
//! notifications belong to the ES module. Borrowed slices never outlive a call.
use super::{
    Scene,
    backend::{AssetId, AssetView, FrameStats, FrameView, RenderBackend},
    wind,
};
use crate::JsResult;
use wasm_bindgen::prelude::*;
mod packet;
pub(super) use packet::{Packet, Passes, Surface};
mod uniforms;
use uniforms::FrameUniforms;

#[wasm_bindgen]
extern "C" {
    pub type GpuBridge;

    #[wasm_bindgen(method, catch)]
    fn stage(this: &GpuBridge, id: usize, bytes: &[u8], maps: &JsValue) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    fn evict(this: &GpuBridge, id: usize) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    fn resize(this: &GpuBridge, width: u32, height: u32) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    fn submit(
        this: &GpuBridge,
        frame: &[f32],
        player: &[f32],
        transforms: &[f32],
        surfaces: &[f32],
        bones: &[f32],
        commands: &[u32],
        spells: &[f32],
    ) -> Result<bool, JsValue>;

    #[wasm_bindgen(method, catch)]
    fn shutdown(this: &GpuBridge, fallback: bool) -> Result<(), JsValue>;
}

// Slots 0..15 are colored scenes, 16..47 textured rigs, 48..53 maps.
pub(super) const fn textured(slot: usize) -> AssetId {
    16 + slot
}

pub(super) struct WebGpu {
    bridge: GpuBridge,
    packet: Packet,
    fallback: bool,
    extent: [u32; 2],
}

impl WebGpu {
    pub fn new(bridge: GpuBridge, fallback: bool) -> Self {
        Self {
            bridge,
            fallback,
            packet: Packet::default(),
            extent: [0; 2],
        }
    }

    pub fn prepare(&mut self, scene: &Scene, frame: FrameView<'_>) {
        self.packet.prepare(scene, frame);
    }
}

impl RenderBackend for WebGpu {
    fn resize(&mut self, extent: [u32; 2]) -> JsResult {
        if self.extent != extent {
            self.bridge.resize(extent[0], extent[1])?;
            self.extent = extent;
        }
        Ok(())
    }

    fn upload(&mut self, asset: AssetView<'_>) -> JsResult {
        let (id, bytes, maps) = match asset {
            AssetView::Chunk(id, bytes) => (id, bytes, &JsValue::UNDEFINED),
            AssetView::Textured(id, bytes, maps) => (textured(id), bytes, maps.as_ref()),
            AssetView::Nature(id, map) => (48 + id, &[][..], map.as_ref()),
        };
        // GLB slots are immutable for this revision. A late retry must not
        // replace validated geometry with a different set of index ranges.
        if matches!(asset, AssetView::Nature(..)) {
            self.evict(id);
        }
        self.bridge.stage(id, bytes, maps)
    }

    fn evict(&mut self, id: AssetId) {
        let _ = self.bridge.evict(id);
    }

    fn render(&mut self, frame: FrameView<'_>) -> JsResult<FrameStats> {
        self.resize(frame.extent)?;
        let p = &self.packet;
        let uniforms = FrameUniforms::new(frame);
        if !self.bridge.submit(
            &uniforms.words(),
            &wind::sample(frame.state),
            p.transforms.as_flattened(),
            p.surfaces.as_flattened(),
            p.bones.as_flattened(),
            p.commands.as_flattened(),
            frame.spells.as_flattened(),
        )? {
            return Err(JsValue::NULL);
        }
        Ok(FrameStats {
            visible_peers: p.peers,
        })
    }

    fn shutdown(&mut self) {
        let _ = self.bridge.shutdown(self.fallback);
    }
}
