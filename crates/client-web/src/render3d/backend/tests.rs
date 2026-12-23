use super::*;
use crate::world_state::tests::joined;
use std::{cell::RefCell, rc::Rc};

#[test]
fn accepts_the_exact_device_floor_and_rejects_each_missing_capability() {
    let limits = [3, 2048, 4, 64, 64, 480, 393_216, 393_216];
    assert!(supports_webgpu(&limits));
    assert!(!supports_webgpu(&[]));
    for field in 0..limits.len() {
        let mut low = limits;
        low[field] -= 1;
        assert!(!supports_webgpu(&low), "field {field}");
    }
    let missing: Selection<Probe> = Selection::new(None);
    assert_eq!(missing.kind(), BackendKind::WebGl2);
}

struct Probe {
    name: &'static str,
    lost: bool,
    log: Rc<RefCell<Vec<(&'static str, u32)>>>,
}

impl RenderBackend for Probe {
    fn resize(&mut self, _: [u32; 2]) -> JsResult {
        Ok(())
    }
    fn upload(&mut self, _: AssetView<'_>) -> JsResult {
        self.log.borrow_mut().push(("upload", 0));
        if self.lost {
            Err(JsValue::NULL)
        } else {
            Ok(())
        }
    }
    fn evict(&mut self, _: AssetId) {}

    fn render(&mut self, frame: FrameView<'_>) -> JsResult<FrameStats> {
        self.log.borrow_mut().push((self.name, frame.t.to_bits()));
        if self.lost {
            Err(JsValue::NULL)
        } else {
            Ok(FrameStats { visible_peers: 7 })
        }
    }

    fn shutdown(&mut self) {
        self.log.borrow_mut().push(("shutdown", 0));
    }
}

#[test]
fn device_lost_replays_the_same_frame_once_before_retiring_and_pins_gl() -> JsResult {
    let (client, _) = joined();
    let state = client.state();
    let view = Frustum::new(state.camera.view_proj(1.6));
    let light = FrameLight::new(&state, 0., Shadow::matrix(&state), view.vp);
    let log = Rc::new(RefCell::new(Vec::new()));
    let probe = |name| Probe {
        name,
        lost: false,
        log: log.clone(),
    };
    let mut selected = Selection::new(Some(probe("gpu")));
    let mut gl = probe("gl");
    assert_eq!(selected.kind(), BackendKind::WebGpu);
    for t in [1., 2., 3.] {
        if t > 1.
            && let Some(device) = selected.active()
        {
            device.lost = true;
        }
        let frame = FrameView {
            spells: &[],
            state: &state,
            view: &view,
            light: &light,
            t,
            wind: t,
            dt: 0.02,
            extent: [1440, 900],
        };
        assert_eq!(selected.present(&mut gl, frame)?.visible_peers, 7);
    }
    selected.fallback();
    assert_eq!(selected.kind(), BackendKind::WebGl2);
    assert_eq!(
        &*log.borrow(),
        &[
            ("gpu", 1f32.to_bits()),
            ("gpu", 2f32.to_bits()),
            ("gl", 2f32.to_bits()),
            ("shutdown", 0),
            ("gl", 3f32.to_bits())
        ]
    );
    Ok(())
}

#[test]
fn loss_while_streaming_holds_the_old_surface_until_the_first_gl_frame() -> JsResult {
    let (client, _) = joined();
    let state = client.state();
    let view = Frustum::new(state.camera.view_proj(1.6));
    let light = FrameLight::new(&state, 0., Shadow::matrix(&state), view.vp);
    let log = Rc::new(RefCell::new(Vec::new()));
    let gpu = Probe {
        name: "gpu",
        lost: true,
        log: log.clone(),
    };
    let mut gl = Probe {
        name: "gl",
        lost: false,
        log: log.clone(),
    };
    let mut selected = Selection::new(Some(gpu));
    for index in [1, 2] {
        selected.upload(AssetView::Chunk(index, &[]));
    }
    assert!(selected.active().is_none());
    assert_eq!(&*log.borrow(), &[("upload", 0)]);
    selected.present(
        &mut gl,
        FrameView {
            spells: &[],
            state: &state,
            view: &view,
            light: &light,
            t: 0.,
            wind: 0.,
            dt: 0.,
            extent: [1024, 768],
        },
    )?;
    assert_eq!(selected.kind(), BackendKind::WebGl2);
    assert_eq!(&*log.borrow(), &[("upload", 0), ("gl", 0), ("shutdown", 0)]);
    Ok(())
}
