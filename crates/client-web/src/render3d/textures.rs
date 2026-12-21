//! Units 0..3 remain reserved for the depth map and the character atlases.
use super::{Gl, JsResult};
use web_sys::{ImageBitmap, WebGlTexture};

pub struct Textures {
    maps: Vec<WebGlTexture>,
}

// Unit 8 is the opaque color and floor-height resolve.
fn unit(i: u32) -> u32 {
    Gl::TEXTURE4 + i + u32::from(i >= 4)
}
const TARGET: u32 = Gl::TEXTURE_2D;
const FALLBACKS: [[u8; 4]; 6] = [
    [128, 128, 128, 0],
    [128, 128, 255, 0],
    [255, 255, 255, 0],
    [255, 255, 255, 0],
    [255, 255, 255, 0],
    [128, 110, 85, 255],
];

fn parameter(gl: &Gl, key: u32, value: u32) -> JsResult {
    gl.tex_parameteri(
        TARGET,
        key,
        i32::try_from(value).map_err(|_| "GL parameter")?,
    );
    Ok(())
}

impl Textures {
    pub fn new(gl: &Gl) -> JsResult<Self> {
        let mut maps = Vec::with_capacity(FALLBACKS.len());
        for (i, pixel) in (0..).zip(FALLBACKS) {
            let tex = gl.create_texture().ok_or("nature texture")?;
            gl.active_texture(unit(i));
            gl.bind_texture(TARGET, Some(&tex));
            gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
                TARGET,
                0,
                i32::try_from(Gl::RGBA8).map_err(|_| "RGBA8")?,
                1,
                1,
                0,
                Gl::RGBA,
                Gl::UNSIGNED_BYTE,
                Some(&pixel),
            )?;
            let wrap = if matches!(i, 2 | 5) {
                Gl::REPEAT
            } else {
                Gl::CLAMP_TO_EDGE
            };
            parameter(gl, Gl::TEXTURE_WRAP_S, wrap)?;
            parameter(gl, Gl::TEXTURE_WRAP_T, wrap)?;
            parameter(gl, Gl::TEXTURE_MIN_FILTER, Gl::LINEAR_MIPMAP_LINEAR)?;
            parameter(gl, Gl::TEXTURE_MAG_FILTER, Gl::LINEAR)?;
            // A 1x1 base is already mip-complete. Keep sprite samples inside their cells too.
            if !matches!(i, 2 | 5) {
                parameter(gl, Gl::TEXTURE_MAX_LEVEL, 3)?;
            }
            if i == 4
                && gl
                    .get_extension("EXT_texture_filter_anisotropic")?
                    .is_some()
            {
                let maximum = gl.get_parameter(0x84ff)?.as_f64().unwrap_or(1.);
                gl.tex_parameterf(TARGET, 0x84fe, if maximum >= 4. { 4. } else { 2. });
            }
            maps.push(tex);
        }
        gl.active_texture(Gl::TEXTURE0);
        Ok(Self { maps })
    }

    pub fn upload(&self, gl: &Gl, index: usize, bitmap: &ImageBitmap) -> JsResult {
        let tex = self.maps.get(index).ok_or("unknown nature texture")?;
        gl.pixel_storei(Gl::UNPACK_FLIP_Y_WEBGL, 0);
        gl.active_texture(unit(u32::try_from(index).map_err(|_| "texture unit")?));
        gl.bind_texture(TARGET, Some(tex));
        let (internal, format) = if index == 5 {
            (Gl::RGB8, Gl::RGB)
        } else {
            (Gl::RGBA8, Gl::RGBA)
        };
        let result = gl.tex_image_2d_with_u32_and_u32_and_image_bitmap(
            TARGET,
            0,
            i32::try_from(internal).map_err(|_| "atlas format")?,
            format,
            Gl::UNSIGNED_BYTE,
            bitmap,
        );
        if result.is_ok() {
            gl.generate_mipmap(TARGET);
        }
        gl.active_texture(Gl::TEXTURE0);
        result
    }
}

// Unit eight holds the resolved opaque image. Its alpha channel stores the
// bed height, in 39 mm increments, until we restore canvas opacity.
pub struct Refraction {
    texture: WebGlTexture,
    size: [i32; 2],
}

impl Refraction {
    pub fn new(gl: &Gl) -> JsResult<Self> {
        let texture = gl.create_texture().ok_or("water background")?;
        gl.active_texture(Gl::TEXTURE8);
        gl.bind_texture(TARGET, Some(&texture));
        // Supply a complete sampler even before the first opaque pass.
        gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
            TARGET,
            0,
            i32::try_from(Gl::RGBA).map_err(|_| "bed format")?,
            1,
            1,
            0,
            Gl::RGBA,
            Gl::UNSIGNED_BYTE,
            None,
        )?;
        parameter(gl, Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE)?;
        parameter(gl, Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE)?;
        parameter(gl, Gl::TEXTURE_MIN_FILTER, Gl::LINEAR)?;
        gl.active_texture(Gl::TEXTURE0);
        Ok(Self {
            texture,
            size: [0; 2],
        })
    }

    pub fn resolve(&mut self, gl: &Gl, wet: bool) {
        let (w, h) = (gl.drawing_buffer_width(), gl.drawing_buffer_height());
        if wet && w > 0 && h > 0 {
            gl.active_texture(Gl::TEXTURE8);
            gl.bind_texture(TARGET, Some(&self.texture));
            if self.size == [w, h] {
                gl.copy_tex_sub_image_2d(TARGET, 0, 0, 0, 0, 0, w, h);
            } else {
                gl.copy_tex_image_2d(TARGET, 0, Gl::RGBA, 0, 0, w, h, 0);
                self.size = [w, h];
            }
            gl.active_texture(Gl::TEXTURE0);
        }
        gl.color_mask(false, false, false, true);
        gl.clear_color(0., 0., 0., 1.);
        gl.clear(Gl::COLOR_BUFFER_BIT);
        gl.color_mask(true, true, true, false);
    }
}
