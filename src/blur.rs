use std::sync::{Arc, Mutex};

use eframe::egui_glow;
use egui::{Color32, Rect};
use glow::HasContext;

struct BlurGlResources {
    program: glow::Program,
    vao: glow::VertexArray,
    tex_a: glow::Texture,
    tex_b: glow::Texture,
    fbo_a: glow::Framebuffer,
    fbo_b: glow::Framebuffer,
    tex_width: i32,
    tex_height: i32,
}

#[derive(Clone)]
pub struct BackdropBlurState {
    inner: Arc<Mutex<Option<BlurGlResources>>>,
}

impl BackdropBlurState {
    pub fn new(gl: &glow::Context) -> Result<Self, String> {
        let resources = init_blur_resources(gl)?;
        Ok(Self {
            inner: Arc::new(Mutex::new(Some(resources))),
        })
    }

    pub fn destroy(&self, gl: &glow::Context) {
        if let Ok(mut guard) = self.inner.lock()
            && let Some(res) = guard.take()
        {
            unsafe {
                gl.delete_program(res.program);
                gl.delete_vertex_array(res.vao);
                gl.delete_texture(res.tex_a);
                gl.delete_texture(res.tex_b);
                gl.delete_framebuffer(res.fbo_a);
                gl.delete_framebuffer(res.fbo_b);
            }
        }
    }

    pub fn paint_callback(
        &self,
        rect: Rect,
        radius: f32,
        tint: Color32,
        opacity: f32,
    ) -> egui::PaintCallback {
        let state = self.inner.clone();
        egui::PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
                let gl = painter.gl();
                if let Ok(mut guard) = state.lock()
                    && let Some(ref mut res) = *guard
                {
                    draw_backdrop_blur(gl, res, &info, radius, tint, opacity);
                }
            })),
        }
    }
}

fn init_blur_resources(gl: &glow::Context) -> Result<BlurGlResources, String> {
    let shader_ver = egui_glow::ShaderVersion::get(gl);
    let ver_decl = shader_ver.version_declaration();
    let es_precision = if shader_ver.is_embedded() {
        "precision highp float;\n"
    } else {
        ""
    };

    let vs_src = format!(
        "{ver_decl}{es_precision}
        out vec2 v_uv;
        void main() {{
            vec2 pos = vec2(
                (gl_VertexID == 1) ? 3.0 : -1.0,
                (gl_VertexID == 2) ? 3.0 : -1.0
            );
            v_uv = pos * 0.5 + 0.5;
            gl_Position = vec4(pos, 0.0, 1.0);
        }}"
    );

    let fs_src = format!(
        "{ver_decl}{es_precision}
        uniform sampler2D u_tex;
        uniform vec2 u_dir;
        uniform vec4 u_tint;
        uniform float u_opacity;
        in vec2 v_uv;
        out vec4 f_color;

        void main() {{
            vec3 sum = texture(u_tex, v_uv).rgb * 0.227027;
            sum += texture(u_tex, v_uv + u_dir * 1.384615).rgb * 0.316216;
            sum += texture(u_tex, v_uv - u_dir * 1.384615).rgb * 0.316216;
            sum += texture(u_tex, v_uv + u_dir * 3.230769).rgb * 0.070270;
            sum += texture(u_tex, v_uv - u_dir * 3.230769).rgb * 0.070270;

            vec3 tinted = mix(sum, u_tint.rgb, u_tint.a);
            f_color = vec4(tinted, u_opacity);
        }}"
    );

    unsafe {
        let vs = gl
            .create_shader(glow::VERTEX_SHADER)
            .map_err(|e| e.to_string())?;
        gl.shader_source(vs, &vs_src);
        gl.compile_shader(vs);
        if !gl.get_shader_compile_status(vs) {
            let log = gl.get_shader_info_log(vs);
            gl.delete_shader(vs);
            return Err(format!("Blur VS error: {log}"));
        }

        let fs = gl
            .create_shader(glow::FRAGMENT_SHADER)
            .map_err(|e| e.to_string())?;
        gl.shader_source(fs, &fs_src);
        gl.compile_shader(fs);
        if !gl.get_shader_compile_status(fs) {
            let log = gl.get_shader_info_log(fs);
            gl.delete_shader(vs);
            gl.delete_shader(fs);
            return Err(format!("Blur FS error: {log}"));
        }

        let program = gl.create_program().map_err(|e| e.to_string())?;
        gl.attach_shader(program, vs);
        gl.attach_shader(program, fs);
        gl.link_program(program);
        gl.delete_shader(vs);
        gl.delete_shader(fs);
        if !gl.get_program_link_status(program) {
            let log = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(format!("Blur link error: {log}"));
        }

        let vao = gl.create_vertex_array().map_err(|e| e.to_string())?;
        let tex_a = create_blur_texture(gl)?;
        let tex_b = create_blur_texture(gl)?;
        let fbo_a = gl.create_framebuffer().map_err(|e| e.to_string())?;
        let fbo_b = gl.create_framebuffer().map_err(|e| e.to_string())?;

        Ok(BlurGlResources {
            program,
            vao,
            tex_a,
            tex_b,
            fbo_a,
            fbo_b,
            tex_width: 0,
            tex_height: 0,
        })
    }
}

unsafe fn create_blur_texture(gl: &glow::Context) -> Result<glow::Texture, String> {
    unsafe {
        let tex = gl.create_texture().map_err(|e| e.to_string())?;
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MIN_FILTER,
            glow::LINEAR as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MAG_FILTER,
            glow::LINEAR as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_S,
            glow::CLAMP_TO_EDGE as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_T,
            glow::CLAMP_TO_EDGE as i32,
        );
        gl.bind_texture(glow::TEXTURE_2D, None);
        Ok(tex)
    }
}

unsafe fn ensure_blur_targets(
    gl: &glow::Context,
    res: &mut BlurGlResources,
    width: i32,
    height: i32,
) {
    if res.tex_width == width && res.tex_height == height {
        return;
    }

    unsafe {
        for (tex, fbo) in [(res.tex_a, res.fbo_a), (res.tex_b, res.fbo_b)] {
            gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA8 as i32,
                width,
                height,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(None),
            );

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(tex),
                0,
            );
        }

        gl.bind_texture(glow::TEXTURE_2D, None);
        gl.bind_framebuffer(glow::FRAMEBUFFER, None);
    }
    res.tex_width = width;
    res.tex_height = height;
}

fn draw_backdrop_blur(
    gl: &glow::Context,
    res: &mut BlurGlResources,
    info: &egui::PaintCallbackInfo,
    radius: f32,
    tint: Color32,
    opacity: f32,
) {
    let screen_w = info.screen_size_px[0] as i32;
    let screen_h = info.screen_size_px[1] as i32;
    if screen_w <= 1 || screen_h <= 1 || opacity <= 0.01 {
        return;
    }

    let half_w = (screen_w / 2).max(1);
    let half_h = (screen_h / 2).max(1);

    unsafe {
        let prev_draw_fbo = gl.get_parameter_i32(glow::DRAW_FRAMEBUFFER_BINDING) as u32;
        let prev_read_fbo = gl.get_parameter_i32(glow::READ_FRAMEBUFFER_BINDING) as u32;
        let prev_draw_fbo_opt =
            std::num::NonZeroU32::new(prev_draw_fbo).map(glow::NativeFramebuffer);
        let prev_read_fbo_opt =
            std::num::NonZeroU32::new(prev_read_fbo).map(glow::NativeFramebuffer);

        let prev_scissor = gl.is_enabled(glow::SCISSOR_TEST);
        let prev_depth = gl.is_enabled(glow::DEPTH_TEST);
        let prev_blend = gl.is_enabled(glow::BLEND);

        ensure_blur_targets(gl, res, half_w, half_h);

        gl.disable(glow::SCISSOR_TEST);
        gl.disable(glow::DEPTH_TEST);
        gl.disable(glow::BLEND);

        // 1. Копируем текущий экран в tex_a в половинном разрешении
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, prev_draw_fbo_opt);
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(res.fbo_a));
        gl.blit_framebuffer(
            0,
            0,
            screen_w,
            screen_h,
            0,
            0,
            half_w,
            half_h,
            glow::COLOR_BUFFER_BIT,
            glow::LINEAR,
        );

        gl.use_program(Some(res.program));
        gl.bind_vertex_array(Some(res.vao));
        gl.active_texture(glow::TEXTURE0);

        let u_tex = gl.get_uniform_location(res.program, "u_tex");
        let u_dir = gl.get_uniform_location(res.program, "u_dir");
        let u_tint = gl.get_uniform_location(res.program, "u_tint");
        let u_opacity = gl.get_uniform_location(res.program, "u_opacity");

        gl.uniform_1_i32(u_tex.as_ref(), 0);

        let scale = (radius * opacity).max(0.25);

        // 2. Горизонтальный проход: tex_a -> fbo_b
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(res.fbo_b));
        gl.viewport(0, 0, half_w, half_h);
        gl.bind_texture(glow::TEXTURE_2D, Some(res.tex_a));
        gl.uniform_2_f32(u_dir.as_ref(), scale / half_w as f32, 0.0);
        gl.uniform_4_f32(u_tint.as_ref(), 0.0, 0.0, 0.0, 0.0);
        gl.uniform_1_f32(u_opacity.as_ref(), 1.0);
        gl.draw_arrays(glow::TRIANGLES, 0, 3);

        // 3. Вертикальный проход: tex_b -> исходный framebuffer (в пределах clip_rect)
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, prev_draw_fbo_opt);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, prev_read_fbo_opt);
        gl.viewport(0, 0, screen_w, screen_h);

        let clip = info.clip_rect_in_pixels();
        gl.enable(glow::SCISSOR_TEST);
        gl.scissor(
            clip.left_px,
            clip.from_bottom_px,
            clip.width_px,
            clip.height_px,
        );
        gl.enable(glow::BLEND);
        gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);

        gl.bind_texture(glow::TEXTURE_2D, Some(res.tex_b));
        gl.uniform_2_f32(u_dir.as_ref(), 0.0, scale / half_h as f32);
        gl.uniform_4_f32(
            u_tint.as_ref(),
            f32::from(tint.r()) / 255.0,
            f32::from(tint.g()) / 255.0,
            f32::from(tint.b()) / 255.0,
            f32::from(tint.a()) / 255.0,
        );
        gl.uniform_1_f32(u_opacity.as_ref(), opacity);
        gl.draw_arrays(glow::TRIANGLES, 0, 3);

        // Восстанавливаем состояния OpenGL
        gl.bind_texture(glow::TEXTURE_2D, None);
        gl.bind_vertex_array(None);
        gl.use_program(None);
        if !prev_scissor {
            gl.disable(glow::SCISSOR_TEST);
        }
        if prev_depth {
            gl.enable(glow::DEPTH_TEST);
        }
        if !prev_blend {
            gl.disable(glow::BLEND);
        }
    }
}
