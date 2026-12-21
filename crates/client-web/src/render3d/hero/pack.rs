use super::{
    Array, Draw, Environment, Gl, GlStateCache, ImageBitmap, JsCast, JsResult, Material,
    WebGlTexture,
};
pub(super) struct Pack {
    pub(super) meshes: Vec<Vec<Draw>>,
    pub(super) materials: Vec<Material>,
    pub(super) textures: Vec<WebGlTexture>,
}

pub(super) fn textures(gl: &Gl, bitmaps: &Array) -> JsResult<Vec<WebGlTexture>> {
    if bitmaps.length() != 3 {
        return Err("missing atlas".into());
    }
    let mut maps = Vec::with_capacity(3);
    gl.pixel_storei(Gl::UNPACK_FLIP_Y_WEBGL, 0);
    // Unit zero stays bound to the shadow map, including during uploads.
    gl.active_texture(Gl::TEXTURE1);
    for (i, format) in (0..).zip([Gl::SRGB8_ALPHA8, Gl::RGBA8, Gl::RGBA8]) {
        let bitmap = bitmaps.get(i).dyn_into::<ImageBitmap>()?;
        let tex = gl.create_texture().ok_or("atlas texture")?;
        gl.bind_texture(Gl::TEXTURE_2D, Some(&tex));
        gl.tex_image_2d_with_u32_and_u32_and_image_bitmap(
            Gl::TEXTURE_2D,
            0,
            i32::try_from(format).map_err(|_| "GL format")?,
            Gl::RGBA,
            Gl::UNSIGNED_BYTE,
            &bitmap,
        )?;
        for (key, value) in [
            (Gl::TEXTURE_MIN_FILTER, Gl::LINEAR_MIPMAP_LINEAR),
            (Gl::TEXTURE_MAG_FILTER, Gl::LINEAR),
        ] {
            gl.tex_parameteri(
                Gl::TEXTURE_2D,
                key,
                i32::try_from(value).map_err(|_| "GL filter")?,
            );
        }
        gl.generate_mipmap(Gl::TEXTURE_2D);
        maps.push(tex);
    }
    gl.active_texture(Gl::TEXTURE0);
    Ok(maps)
}

impl Pack {
    pub(super) fn bind(&self, gl: &Gl) {
        for (unit, tex) in (Gl::TEXTURE1..).zip(&self.textures) {
            gl.active_texture(unit);
            gl.bind_texture(Gl::TEXTURE_2D, Some(tex));
        }
        gl.active_texture(Gl::TEXTURE0);
    }

    pub(super) fn hooded(
        &self,
        gl: &GlStateCache,
        class: usize,
        env: Option<&Environment>,
        extended: bool,
    ) {
        for (i, draw) in self.meshes[0].iter().enumerate() {
            if let Some(light) = env {
                light.surface(gl, &self.materials[draw.material]);
            }
            let hidden = if extended {
                super::wearables::hair(class, i)
            } else {
                super::coverage::hair(class, i)
            };
            draw.submit_uncovered(gl, hidden);
        }
    }

    pub(super) fn draw(&self, gl: &GlStateCache, mesh: usize, env: Option<&Environment>) {
        for draw in &self.meshes[mesh] {
            if let Some(light) = env {
                light.surface(gl, &self.materials[draw.material]);
            }
            draw.submit(gl);
        }
    }
}
