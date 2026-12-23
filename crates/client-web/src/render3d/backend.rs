//! The world, poses and asset revisions survive a device loss. Only the
//! presentation backend changes. No second update of the ECS or input clock.
use super::{
    Chunk, Frustum, GlDisplay, GpuBridge, HtmlCanvasElement, JsResult, Scene, State, botanical,
    environment::FrameLight, shadow::Shadow, webgpu::WebGpu,
};
use wasm_bindgen::prelude::*;
use web_sys::ImageBitmap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum BackendKind {
    WebGpu,
    WebGl2,
}

// Adapter and device share this preflight. Per-allocation checks stay at the
// WebGPU call site, where the actual extent and instance counts are known.
#[wasm_bindgen]
pub fn supports_webgpu(limits: &[u32]) -> bool {
    const MIN: [u32; 8] = [3, 2048, 4, 64, 64, 480, 393_216, 393_216];
    limits.len() == MIN.len() && limits.iter().zip(MIN).all(|(&actual, min)| actual >= min)
}

#[derive(Clone, Copy)]
pub(super) enum AssetView<'a> {
    Chunk(usize, &'a [u8]),
    Textured(usize, &'a [u8], &'a js_sys::Array),
    Nature(usize, &'a ImageBitmap),
}

pub(super) type AssetId = usize;
pub(super) type RenderError = JsValue;

#[derive(Clone, Copy)]
pub(super) struct FrameView<'a> {
    pub state: &'a State<'a>,
    pub view: &'a Frustum,
    pub light: &'a FrameLight,
    pub spells: &'a [[f32; 8]],
    pub t: f32,
    pub wind: f32,
    pub dt: f32,
    pub extent: [u32; 2],
}

impl FrameView<'_> {
    // First slot and count in the ambient pool. Both backends show at most
    // one kind at a time, even on a rainy night with the lamps switched on.
    pub fn weather_particles(self) -> Option<(u16, u16)> {
        let s = self.state;
        if s.ui.reduced_motion
            || s.combat.battle.is_some()
            || s.hero.preview.is_some()
            || self.light.biome[3] >= 0.5
        {
            return None;
        }
        let [_, code, _, lamps] = self.light.climate;
        if code > 2.5 {
            Some((0, 760))
        } else if (0.5..1.5).contains(&code) {
            Some((760, 192))
        } else {
            (lamps > 0.).then_some((952, 44))
        }
    }
}

pub(super) struct FrameStats {
    pub visible_peers: u32,
}

pub(super) trait RenderBackend {
    fn resize(&mut self, extent: [u32; 2]) -> Result<(), RenderError>;
    fn upload(&mut self, asset: AssetView<'_>) -> Result<(), RenderError>;
    fn evict(&mut self, id: AssetId);
    fn render(&mut self, frame: FrameView<'_>) -> Result<FrameStats, RenderError>;
    fn shutdown(&mut self);
}

// A short-lived view lets GL populate its resident cache while decoding
// shared assets, without making the native renderer depend on a GL context.
struct WebGl2<'a> {
    scene: &'a mut Scene,
    display: Option<&'a mut GlDisplay>,
}

impl RenderBackend for WebGl2<'_> {
    fn resize(&mut self, extent: [u32; 2]) -> JsResult {
        self.display.as_ref().ok_or(JsValue::NULL)?.viewport(extent)
    }

    fn upload(&mut self, asset: AssetView<'_>) -> JsResult {
        let gl = self.display.as_ref().map(|d| &*d.gl);
        match asset {
            AssetView::Chunk(7, bytes) if self.scene.plants.is_none() => {
                let plants = botanical::Plants::upload(gl, bytes)?;
                if let Some(d) = &mut self.display {
                    d.fx.pool.crowns = plants.crowns();
                }
                self.scene.plants = Some(plants);
            }
            AssetView::Chunk(id, bytes)
                if id != 7 && !self.scene.chunks.iter().any(|c| c.index == id) =>
            {
                self.scene.chunks.push(Chunk::upload(gl, id, bytes)?);
            }
            AssetView::Chunk(..) => {}
            AssetView::Textured(id, bytes, maps) => {
                self.scene.heroes.upload(gl, id, bytes, maps)?;
            }
            AssetView::Nature(id, map) => {
                if let Some(d) = &self.display {
                    d.textures.upload(&d.gl, id, map)?;
                }
            }
        }
        Ok(())
    }

    fn evict(&mut self, id: AssetId) {
        self.scene.chunks.retain(|c| c.index != id);
    }

    fn render(&mut self, frame: FrameView<'_>) -> JsResult<FrameStats> {
        self.display
            .as_mut()
            .ok_or(JsValue::NULL)?
            .draw(self.scene, frame)?;
        Ok(FrameStats {
            visible_peers: self.scene.heroes.visible_peers(),
        })
    }

    fn shutdown(&mut self) {
        self.scene.chunks.clear();
        self.scene.plants = None;
    }
}

// An upload can fail between frames. Keep the last surface alive but stop
// feeding it assets until the next presentation can paint GL underneath.
struct Selection<T> {
    native: Option<T>,
    retiring: bool,
}

impl<T: RenderBackend> Selection<T> {
    fn new(native: Option<T>) -> Self {
        Self {
            native,
            retiring: false,
        }
    }

    fn active(&mut self) -> Option<&mut T> {
        self.native.as_mut().filter(|_| !self.retiring)
    }

    fn upload(&mut self, asset: AssetView<'_>) {
        if let Some(device) = self.active()
            && device.upload(asset).is_err()
        {
            self.retiring = true;
        }
    }

    fn kind(&self) -> BackendKind {
        if self.native.is_some() {
            BackendKind::WebGpu
        } else {
            BackendKind::WebGl2
        }
    }

    fn present(
        &mut self,
        gl: &mut impl RenderBackend,
        frame: FrameView<'_>,
    ) -> JsResult<FrameStats> {
        if let Some(gpu) = self.active()
            && let Ok(stats) = gpu.render(frame)
        {
            return Ok(stats);
        }
        let result = gl.render(frame);
        self.fallback();
        result
    }

    fn fallback(&mut self) {
        if let Some(mut gpu) = self.native.take() {
            gpu.shutdown();
        }
    }
}

pub(crate) struct Renderer {
    scene: Scene,
    display: Option<GlDisplay>,
    selection: Selection<WebGpu>,
    visible: u32,
}

impl Renderer {
    pub fn new(canvas: &HtmlCanvasElement, bytes: &[u8], gpu: Option<GpuBridge>) -> JsResult<Self> {
        let display = match GlDisplay::new(canvas) {
            Ok(gl) => Some(gl),
            Err(error) if gpu.is_none() => return Err(error),
            Err(_) => None,
        };
        let mut renderer = Self {
            scene: Scene::new(),
            selection: Selection::new(gpu.map(|b| WebGpu::new(b, display.is_some()))),
            display,
            visible: 0,
        };
        renderer.stream(0, bytes)?;
        Ok(renderer)
    }

    fn upload(&mut self, asset: AssetView<'_>) -> JsResult {
        // Validate once in Rust before exposing any accessor ranges to JS.
        // The GL objects double as the replay cache and portrait resources.
        WebGl2 {
            scene: &mut self.scene,
            display: self.display.as_mut(),
        }
        .upload(asset)?;
        self.selection.upload(asset);
        Ok(())
    }

    pub fn stream(&mut self, id: usize, bytes: &[u8]) -> JsResult {
        self.upload(AssetView::Chunk(id, bytes))
    }

    pub fn stream_textured(&mut self, id: usize, bytes: &[u8], maps: &js_sys::Array) -> JsResult {
        self.upload(AssetView::Textured(id, bytes, maps))
    }

    pub fn stream_nature(&mut self, id: usize, map: &ImageBitmap) -> JsResult {
        self.upload(AssetView::Nature(id, map))
    }

    pub fn has_monster(&self, kind: u8) -> bool {
        self.scene.has_monster(kind)
    }

    pub fn portrait(&self, look: [u8; 12], gear: [u8; 4], yaw: f32, time: f32) {
        if let Some(d) = &self.display {
            d.gl.begin();
            d.actors
                .portrait(&d.gl, &self.scene.heroes, look, gear, yaw, time);
        }
    }

    pub fn visible_peers(&self) -> u32 {
        self.visible
    }

    pub fn frame(
        &mut self,
        state: &State,
        t: f32,
        aspect: f32,
        dt: f32,
        canvas: &HtmlCanvasElement,
    ) -> Frustum {
        let view = Frustum::new(state.camera.view_proj(aspect));
        let extent = [canvas.width(), canvas.height()];
        if extent.contains(&0) {
            return view;
        }
        for c in &mut self.scene.chunks {
            c.animate(state, t);
        }
        self.scene.heroes.prepare(state, t, &view);
        let wind = if state.ui.reduced_motion { 0. } else { t };
        let light = FrameLight::new(state, wind, Shadow::matrix(state), view.vp);
        // The native pass and tactical overlay borrow exactly the same rows.
        let mut contacts = [[0.; 8]; 64];
        let frame = FrameView {
            spells: FrameView::contacts(state, &mut contacts),
            state,
            view: &view,
            light: &light,
            t,
            wind,
            dt,
            extent,
        };
        if let Some(gpu) = self.selection.active() {
            gpu.prepare(&self.scene, frame);
        }
        let mut gl = WebGl2 {
            scene: &mut self.scene,
            display: self.display.as_mut(),
        };
        self.visible = self
            .selection
            .present(&mut gl, frame)
            .map_or(0, |s| s.visible_peers);
        if self.selection.kind() == BackendKind::WebGpu
            && let Some(display) = &mut self.display
        {
            let _ = display.overlay(&self.scene, frame);
        }
        view
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        self.selection.fallback();
        WebGl2 {
            scene: &mut self.scene,
            display: self.display.as_mut(),
        }
        .shutdown();
    }
}

#[cfg(test)]
mod tests;
