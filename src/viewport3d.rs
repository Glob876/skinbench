use std::sync::{Arc, Mutex};

use bytemuck::{Pod, Zeroable};
use eframe::egui_glow;
use egui::{Pos2, Rect};
use glam::{Mat4, Vec3, Vec4};
use glow::HasContext;

use crate::canvas::{SKIN_SIZE, SkinCanvas};
use crate::skin_model::{
    BoxDef, BoxId, FaceDir, SkinLayer, SkinModelType, SkinPose, build_skin_boxes,
};

#[derive(Clone, Debug)]
pub struct OrbitCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub target: Vec3,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            yaw: 0.45,
            pitch: 0.22,
            distance: 56.0,
            target: Vec3::new(0.0, 16.0, 0.0),
        }
    }
}

impl OrbitCamera {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn eye(&self) -> Vec3 {
        let cos_p = self.pitch.cos();
        let offset = Vec3::new(
            self.distance * cos_p * self.yaw.sin(),
            self.distance * self.pitch.sin(),
            self.distance * cos_p * self.yaw.cos(),
        );
        self.target + offset
    }

    pub fn view_matrix(&self) -> Mat4 {
        Mat4::look_at_rh(self.eye(), self.target, Vec3::Y)
    }

    pub fn proj_matrix(&self, aspect: f32) -> Mat4 {
        let safe_aspect = aspect.max(0.05);
        let base_fov_y = 38.0_f32.to_radians();
        // Если вьюпорт узкий по ширине, расширяем вертикальный FOV, чтобы модель не обрезалась по бокам
        let fov_y = if safe_aspect < 0.72 {
            let tan_half = (base_fov_y * 0.5).tan() * (0.72 / safe_aspect);
            (2.0 * tan_half.atan()).min(72.0_f32.to_radians())
        } else {
            base_fov_y
        };
        Mat4::perspective_rh_gl(fov_y, safe_aspect, 0.5, 400.0)
    }

    /// Строит мировой луч (origin, normalized_dir) из экранной точки внутри вьюпорта.
    pub fn screen_ray(&self, pos: Pos2, rect: Rect) -> (Vec3, Vec3) {
        let nx = ((pos.x - rect.min.x) / rect.width().max(1.0)) * 2.0 - 1.0;
        let ny = 1.0 - ((pos.y - rect.min.y) / rect.height().max(1.0)) * 2.0;

        let aspect = rect.width() / rect.height().max(1.0);
        let inv_vp = (self.proj_matrix(aspect) * self.view_matrix()).inverse();

        let near_clip = Vec4::new(nx, ny, -1.0, 1.0);
        let far_clip = Vec4::new(nx, ny, 1.0, 1.0);

        let near_w = inv_vp * near_clip;
        let far_w = inv_vp * far_clip;

        let near_pt = near_w.truncate() / near_w.w;
        let far_pt = far_w.truncate() / far_w.w;

        let dir = (far_pt - near_pt).normalize_or_zero();
        (near_pt, dir)
    }
}

#[derive(Clone, Debug)]
pub struct RayHit {
    pub box_id: BoxId,
    pub face: FaceDir,
    pub u: u32,
    pub v: u32,
    pub distance: f32,
}

/// Определяет пиксель скина (u, v), на который указывает 3D-луч.
pub fn raycast_skin(
    ray_origin: Vec3,
    ray_dir: Vec3,
    model_type: SkinModelType,
    pose: SkinPose,
    visibility: &[bool; 12],
    canvas: &SkinCanvas,
    skip_transparent_overlay: bool,
) -> Option<RayHit> {
    let boxes = build_skin_boxes(model_type);
    let mut hits: Vec<RayHit> = Vec::new();

    for (idx, box_def) in boxes.iter().enumerate() {
        if !visibility[idx] {
            continue;
        }
        let world = box_def.world_transform(pose);
        let inv_world = world.inverse();

        let local_origin = inv_world.transform_point3(ray_origin);
        let local_dir = inv_world.transform_vector3(ray_dir);

        for face in FaceDir::ALL {
            let normal = face.local_normal();
            let denom = local_dir.dot(normal);
            // Пропускаем грани, отвернутые от камеры или параллельные лучу
            if denom >= -1e-5 {
                continue;
            }

            let quad = box_def.face_quad_local(face);
            let p00 = quad[0];
            let p10 = quad[1];
            let p01 = quad[3];

            let t_hit = (p00 - local_origin).dot(normal) / denom;
            if t_hit <= 0.0 {
                continue;
            }

            let local_hit = local_origin + local_dir * t_hit;
            let delta = local_hit - p00;
            let e_u = p10 - p00;
            let e_v = p01 - p00;

            let s = delta.dot(e_u) / e_u.length_squared();
            let t = delta.dot(e_v) / e_v.length_squared();

            if !(0.0..=1.0).contains(&s) || !(0.0..=1.0).contains(&t) {
                continue;
            }

            let rect = box_def.face_uv(face);
            let lx = (s * rect.w as f32).floor().clamp(0.0, (rect.w - 1) as f32) as u32;
            let ly = (t * rect.h as f32).floor().clamp(0.0, (rect.h - 1) as f32) as u32;
            let u = rect.u + lx;
            let v = rect.v + ly;

            if skip_transparent_overlay && box_def.id.layer() == SkinLayer::Overlay {
                let px = canvas.pixel(u, v);
                if px[3] == 0 {
                    continue;
                }
            }

            let world_hit = world.transform_point3(local_hit);
            let world_dist = (world_hit - ray_origin).length();

            hits.push(RayHit {
                box_id: box_def.id,
                face,
                u,
                v,
                distance: world_dist,
            });
        }
    }

    hits.sort_by(|a, b| a.distance.total_cmp(&b.distance));
    hits.into_iter().next()
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SkinVertex {
    pos: [f32; 3],
    normal: [f32; 3],
    uv_px: [f32; 2],
    uv_bounds: [f32; 4],
    is_overlay: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LineVertex {
    pos: [f32; 3],
    color: [f32; 4],
}

pub struct RenderParams {
    pub camera: OrbitCamera,
    pub model_type: SkinModelType,
    pub pose: SkinPose,
    pub visibility: [bool; 12],
    pub show_grid: bool,
    pub show_pixel_grid: bool,
    pub hover_px: Option<(u32, u32)>,
    pub bg_color: egui::Color32,
}

struct GlResources {
    skin_program: glow::Program,
    skin_vao: glow::VertexArray,
    skin_vbo: glow::Buffer,
    skin_vertex_count: i32,
    skin_tex: glow::Texture,

    grid_program: glow::Program,
    grid_vao: glow::VertexArray,
    grid_vbo: glow::Buffer,
    grid_vertex_count: i32,

    uploaded_version: u64,
    cached_mesh_key: Option<(SkinModelType, SkinPose, [bool; 12])>,
}

#[derive(Clone)]
pub struct Viewport3dState {
    inner: Arc<Mutex<Option<GlResources>>>,
}

impl Viewport3dState {
    pub fn new(gl: &glow::Context, canvas: &SkinCanvas) -> Result<Self, String> {
        let resources = init_gl_resources(gl, canvas)?;
        Ok(Self {
            inner: Arc::new(Mutex::new(Some(resources))),
        })
    }

    pub fn destroy(&self, gl: &glow::Context) {
        if let Ok(mut guard) = self.inner.lock()
            && let Some(res) = guard.take()
        {
            unsafe {
                gl.delete_program(res.skin_program);
                gl.delete_vertex_array(res.skin_vao);
                gl.delete_buffer(res.skin_vbo);
                gl.delete_texture(res.skin_tex);
                gl.delete_program(res.grid_program);
                gl.delete_vertex_array(res.grid_vao);
                gl.delete_buffer(res.grid_vbo);
            }
        }
    }

    pub fn paint_callback(
        &self,
        rect: Rect,
        params: RenderParams,
        pixels: Arc<Vec<[u8; 4]>>,
        canvas_version: u64,
    ) -> egui::PaintCallback {
        let state = self.inner.clone();
        egui::PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
                let gl = painter.gl();
                if let Ok(mut guard) = state.lock()
                    && let Some(ref mut res) = *guard
                {
                    draw_scene(gl, res, &info, &params, &pixels, canvas_version);
                }
            })),
        }
    }
}

fn init_gl_resources(gl: &glow::Context, canvas: &SkinCanvas) -> Result<GlResources, String> {
    let shader_ver = egui_glow::ShaderVersion::get(gl);
    let ver_decl = shader_ver.version_declaration();
    let es_precision = if shader_ver.is_embedded() {
        "precision highp float;\n"
    } else {
        ""
    };

    let skin_vs = format!(
        "{ver_decl}{es_precision}
        uniform mat4 u_mvp;
        in vec3 a_pos;
        in vec3 a_normal;
        in vec2 a_uv_px;
        in vec4 a_uv_bounds;
        in float a_is_overlay;

        out vec3 v_normal;
        out vec2 v_uv_px;
        out vec4 v_uv_bounds;
        out float v_is_overlay;

        void main() {{
            gl_Position = u_mvp * vec4(a_pos, 1.0);
            v_normal = a_normal;
            v_uv_px = a_uv_px;
            v_uv_bounds = a_uv_bounds;
            v_is_overlay = a_is_overlay;
        }}"
    );

    let skin_fs = format!(
        "{ver_decl}{es_precision}
        uniform sampler2D u_tex;
        uniform int u_show_pixel_grid;
        uniform int u_overlay_grid_pass;
        uniform ivec2 u_hover_px;
        uniform int u_has_hover;

        in vec3 v_normal;
        in vec2 v_uv_px;
        in vec4 v_uv_bounds;
        in float v_is_overlay;

        out vec4 f_color;

        void main() {{
            vec2 clamped = clamp(v_uv_px, v_uv_bounds.xy + 0.001, v_uv_bounds.zw - 0.001);
            vec2 f = fract(clamped);
            vec2 dist_uv = min(f, 1.0 - f);
            vec2 fw = max(fwidth(clamped), vec2(0.0001));
            float px_per_texel = 1.0 / max(fw.x, fw.y);
            float zoom_fade = smoothstep(3.0, 7.0, px_per_texel);
            vec2 dist_scr = dist_uv / fw;
            float d = min(dist_scr.x, dist_scr.y);
            float grid_line = (1.0 - smoothstep(0.0, 0.7, d)) * zoom_fade;

            ivec2 px = ivec2(floor(clamped));
            vec2 sample_uv = (vec2(px) + 0.5) / 64.0;
            vec4 texel = texture(u_tex, sample_uv);

            if (u_overlay_grid_pass == 1) {{
                if (v_is_overlay < 0.5 || texel.a >= 0.003 || !gl_FrontFacing) {{
                    discard;
                }}

                float grid_strength = (u_show_pixel_grid == 1) ? 0.30 : 0.14;
                vec3 out_rgb = vec3(0.32, 0.86, 0.52);
                float out_alpha = grid_line * grid_strength;

                if (u_has_hover == 1 && px == u_hover_px) {{
                    float edge = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y));
                    if (edge < 0.14) {{
                        out_rgb = vec3(0.38, 0.92, 0.58);
                        out_alpha = 0.90;
                    }} else {{
                        out_rgb = vec3(0.38, 0.92, 0.58);
                        out_alpha = max(out_alpha, 0.16);
                    }}
                }}

                if (out_alpha < 0.01) {{
                    discard;
                }}
                f_color = vec4(out_rgb, out_alpha);
                return;
            }}

            if (v_is_overlay > 0.5 && texel.a < 0.003) {{
                discard;
            }}

            vec3 base_rgb = texel.rgb;
            if (v_is_overlay < 0.5 && texel.a < 0.05) {{
                // Полупрозрачная тёмная болванка для пустых пикселей базового слоя
                float checker = mod(float(px.x + px.y), 2.0);
                base_rgb = mix(vec3(0.07, 0.09, 0.08), vec3(0.10, 0.13, 0.11), checker);
            }} else if (v_is_overlay < 0.5 && texel.a < 0.999) {{
                vec3 bg = vec3(0.07, 0.09, 0.08);
                base_rgb = mix(bg, texel.rgb, texel.a);
            }}

            // Мягкое направленное освещение в стиле Blockbench (сохраняет читаемость цветов)
            vec3 n = normalize(v_normal);
            vec3 light_a = normalize(vec3(0.45, 0.85, 0.65));
            vec3 light_b = normalize(vec3(-0.55, -0.25, -0.50));
            float diff_a = max(dot(n, light_a), 0.0) * 0.24;
            float diff_b = max(dot(n, light_b), 0.0) * 0.08;
            float shade = 0.76 + diff_a + diff_b;
            vec3 lit_rgb = clamp(base_rgb * shade, 0.0, 1.0);

            if (u_show_pixel_grid == 1) {{
                vec3 grid_col = (v_is_overlay > 0.5) ? vec3(0.32, 0.86, 0.52) : vec3(0.56, 0.68, 0.60);
                float line_alpha = grid_line * ((v_is_overlay > 0.5) ? 0.30 : 0.24);
                lit_rgb = mix(lit_rgb, grid_col, line_alpha);
            }}

            if (u_has_hover == 1 && px == u_hover_px) {{
                float edge = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y));
                if (edge < 0.14) {{
                    lit_rgb = vec3(0.28, 0.86, 0.50);
                }} else {{
                    lit_rgb = mix(lit_rgb, vec3(1.0), 0.18);
                }}
            }}

            f_color = vec4(lit_rgb, 1.0);
        }}"
    );

    let grid_vs = format!(
        "{ver_decl}{es_precision}
        uniform mat4 u_mvp;
        in vec3 a_pos;
        in vec4 a_color;
        out vec4 v_color;
        void main() {{
            gl_Position = u_mvp * vec4(a_pos, 1.0);
            v_color = a_color;
        }}"
    );

    let grid_fs = format!(
        "{ver_decl}{es_precision}
        in vec4 v_color;
        out vec4 f_color;
        void main() {{
            f_color = v_color;
        }}"
    );

    let skin_program = compile_program(
        gl,
        &skin_vs,
        &skin_fs,
        &[
            (0, "a_pos"),
            (1, "a_normal"),
            (2, "a_uv_px"),
            (3, "a_uv_bounds"),
            (4, "a_is_overlay"),
        ],
    )?;
    let grid_program = compile_program(gl, &grid_vs, &grid_fs, &[(0, "a_pos"), (1, "a_color")])?;

    unsafe {
        let skin_vao = gl.create_vertex_array().map_err(|e| e.to_string())?;
        let skin_vbo = gl.create_buffer().map_err(|e| e.to_string())?;

        gl.bind_vertex_array(Some(skin_vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(skin_vbo));
        let stride = std::mem::size_of::<SkinVertex>() as i32;
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, stride, 0);
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_pointer_f32(1, 3, glow::FLOAT, false, stride, 12);
        gl.enable_vertex_attrib_array(2);
        gl.vertex_attrib_pointer_f32(2, 2, glow::FLOAT, false, stride, 24);
        gl.enable_vertex_attrib_array(3);
        gl.vertex_attrib_pointer_f32(3, 4, glow::FLOAT, false, stride, 32);
        gl.enable_vertex_attrib_array(4);
        gl.vertex_attrib_pointer_f32(4, 1, glow::FLOAT, false, stride, 48);
        gl.bind_vertex_array(None);

        let grid_vao = gl.create_vertex_array().map_err(|e| e.to_string())?;
        let grid_vbo = gl.create_buffer().map_err(|e| e.to_string())?;
        let grid_vertices = build_floor_grid_vertices();

        gl.bind_vertex_array(Some(grid_vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(grid_vbo));
        gl.buffer_data_u8_slice(
            glow::ARRAY_BUFFER,
            bytemuck::cast_slice(&grid_vertices),
            glow::STATIC_DRAW,
        );
        let g_stride = std::mem::size_of::<LineVertex>() as i32;
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, g_stride, 0);
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_pointer_f32(1, 4, glow::FLOAT, false, g_stride, 12);
        gl.bind_vertex_array(None);

        let skin_tex = gl.create_texture().map_err(|e| e.to_string())?;
        gl.bind_texture(glow::TEXTURE_2D, Some(skin_tex));
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MIN_FILTER,
            glow::NEAREST as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MAG_FILTER,
            glow::NEAREST as i32,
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
        upload_texture(gl, skin_tex, &canvas.pixels);
        gl.bind_texture(glow::TEXTURE_2D, None);

        Ok(GlResources {
            skin_program,
            skin_vao,
            skin_vbo,
            skin_vertex_count: 0,
            skin_tex,
            grid_program,
            grid_vao,
            grid_vbo,
            grid_vertex_count: grid_vertices.len() as i32,
            uploaded_version: canvas.version,
            cached_mesh_key: None,
        })
    }
}

fn draw_scene(
    gl: &glow::Context,
    res: &mut GlResources,
    info: &egui::PaintCallbackInfo,
    params: &RenderParams,
    pixels: &[[u8; 4]],
    canvas_version: u64,
) {
    if res.uploaded_version != canvas_version {
        upload_texture(gl, res.skin_tex, pixels);
        res.uploaded_version = canvas_version;
    }

    unsafe {
        let mesh_key = (params.model_type, params.pose, params.visibility);
        if res.cached_mesh_key != Some(mesh_key) {
            let verts =
                build_skin_mesh_vertices(params.model_type, params.pose, &params.visibility);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(res.skin_vbo));
            gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                bytemuck::cast_slice(&verts),
                glow::DYNAMIC_DRAW,
            );
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            res.skin_vertex_count = verts.len() as i32;
            res.cached_mesh_key = Some(mesh_key);
        }

        let vp_px = info.viewport_in_pixels();
        let clip_px = info.clip_rect_in_pixels();

        gl.viewport(
            vp_px.left_px,
            vp_px.from_bottom_px,
            vp_px.width_px,
            vp_px.height_px,
        );
        gl.enable(glow::SCISSOR_TEST);
        gl.scissor(
            clip_px.left_px,
            clip_px.from_bottom_px,
            clip_px.width_px,
            clip_px.height_px,
        );

        gl.clear_color(
            f32::from(params.bg_color.r()) / 255.0,
            f32::from(params.bg_color.g()) / 255.0,
            f32::from(params.bg_color.b()) / 255.0,
            1.0,
        );
        gl.clear_depth_f32(1.0);
        gl.enable(glow::DEPTH_TEST);
        gl.depth_mask(true);
        gl.depth_func(glow::LESS);
        gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);

        let aspect = (vp_px.width_px as f32) / (vp_px.height_px.max(1) as f32);
        let mvp = params.camera.proj_matrix(aspect) * params.camera.view_matrix();
        let mvp_slice: &[f32; 16] = mvp.as_ref();

        // 1. Сетка пола
        if params.show_grid && res.grid_vertex_count > 0 {
            gl.use_program(Some(res.grid_program));
            if let Some(loc) = gl.get_uniform_location(res.grid_program, "u_mvp") {
                gl.uniform_matrix_4_f32_slice(Some(&loc), false, mvp_slice);
            }
            gl.bind_vertex_array(Some(res.grid_vao));
            gl.draw_arrays(glow::LINES, 0, res.grid_vertex_count);
        }

        // 2. Модель игрока (без backface culling, чтобы был виден второй слой изнутри)
        if res.skin_vertex_count > 0 {
            gl.disable(glow::CULL_FACE);
            gl.use_program(Some(res.skin_program));

            if let Some(loc) = gl.get_uniform_location(res.skin_program, "u_mvp") {
                gl.uniform_matrix_4_f32_slice(Some(&loc), false, mvp_slice);
            }
            if let Some(loc) = gl.get_uniform_location(res.skin_program, "u_tex") {
                gl.uniform_1_i32(Some(&loc), 0);
            }
            if let Some(loc) = gl.get_uniform_location(res.skin_program, "u_show_pixel_grid") {
                gl.uniform_1_i32(Some(&loc), i32::from(params.show_pixel_grid));
            }
            if let Some(loc) = gl.get_uniform_location(res.skin_program, "u_has_hover") {
                gl.uniform_1_i32(Some(&loc), i32::from(params.hover_px.is_some()));
            }
            if let Some(loc) = gl.get_uniform_location(res.skin_program, "u_hover_px") {
                let (hx, hy) = params.hover_px.unwrap_or((0, 0));
                gl.uniform_2_i32(Some(&loc), hx as i32, hy as i32);
            }

            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(res.skin_tex));
            gl.bind_vertex_array(Some(res.skin_vao));

            // Проход 0: базовый слой и непрозрачные пиксели 2-го слоя
            gl.disable(glow::BLEND);
            gl.depth_mask(true);
            if let Some(loc) = gl.get_uniform_location(res.skin_program, "u_overlay_grid_pass") {
                gl.uniform_1_i32(Some(&loc), 0);
            }
            gl.draw_arrays(glow::TRIANGLES, 0, res.skin_vertex_count);

            // Проход 1: собственная полупрозрачная сетка и подсветка пикселя 2-го слоя
            gl.enable(glow::BLEND);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            gl.depth_mask(false);
            if let Some(loc) = gl.get_uniform_location(res.skin_program, "u_overlay_grid_pass") {
                gl.uniform_1_i32(Some(&loc), 1);
            }
            gl.draw_arrays(glow::TRIANGLES, 0, res.skin_vertex_count);

            gl.depth_mask(true);
            gl.disable(glow::BLEND);
        }

        // Восстанавливаем чистое GL-состояние для egui
        gl.bind_vertex_array(None);
        gl.bind_texture(glow::TEXTURE_2D, None);
        gl.use_program(None);
        gl.disable(glow::DEPTH_TEST);
        gl.disable(glow::CULL_FACE);
    }
}

fn upload_texture(gl: &glow::Context, tex: glow::Texture, pixels: &[[u8; 4]]) {
    let bytes: &[u8] = bytemuck::cast_slice(pixels);
    unsafe {
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA8 as i32,
            SKIN_SIZE as i32,
            SKIN_SIZE as i32,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(bytes)),
        );
    }
}

fn compile_program(
    gl: &glow::Context,
    vs_src: &str,
    fs_src: &str,
    attribs: &[(u32, &str)],
) -> Result<glow::Program, String> {
    unsafe {
        let vs = gl
            .create_shader(glow::VERTEX_SHADER)
            .map_err(|e| e.to_string())?;
        gl.shader_source(vs, vs_src);
        gl.compile_shader(vs);
        if !gl.get_shader_compile_status(vs) {
            let log = gl.get_shader_info_log(vs);
            gl.delete_shader(vs);
            return Err(format!("Vertex shader error: {log}"));
        }

        let fs = gl
            .create_shader(glow::FRAGMENT_SHADER)
            .map_err(|e| e.to_string())?;
        gl.shader_source(fs, fs_src);
        gl.compile_shader(fs);
        if !gl.get_shader_compile_status(fs) {
            let log = gl.get_shader_info_log(fs);
            gl.delete_shader(vs);
            gl.delete_shader(fs);
            return Err(format!("Fragment shader error: {log}"));
        }

        let program = gl.create_program().map_err(|e| e.to_string())?;
        gl.attach_shader(program, vs);
        gl.attach_shader(program, fs);
        for &(location, name) in attribs {
            gl.bind_attrib_location(program, location, name);
        }
        gl.link_program(program);
        gl.delete_shader(vs);
        gl.delete_shader(fs);

        if !gl.get_program_link_status(program) {
            let log = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(format!("Shader link error: {log}"));
        }

        Ok(program)
    }
}

fn build_skin_mesh_vertices(
    model_type: SkinModelType,
    pose: SkinPose,
    visibility: &[bool; 12],
) -> Vec<SkinVertex> {
    let boxes = build_skin_boxes(model_type);
    let mut vertices = Vec::with_capacity(12 * 6 * 6);

    // Рисуем сначала базовый слой, затем второй слой
    for target_layer in [SkinLayer::Base, SkinLayer::Overlay] {
        for (idx, box_def) in boxes.iter().enumerate() {
            if !visibility[idx] || box_def.id.layer() != target_layer {
                continue;
            }
            push_box_vertices(&mut vertices, box_def, pose);
        }
    }

    vertices
}

fn push_box_vertices(out: &mut Vec<SkinVertex>, box_def: &BoxDef, pose: SkinPose) {
    let world = box_def.world_transform(pose);
    let is_overlay = if box_def.id.layer() == SkinLayer::Overlay {
        1.0
    } else {
        0.0
    };

    for face in FaceDir::ALL {
        let quad = box_def.face_quad_local(face);
        let normal = world.transform_vector3(face.local_normal()).normalize();
        let uv_rect = box_def.face_uv(face);

        let u0 = uv_rect.u as f32;
        let v0 = uv_rect.v as f32;
        let u1 = (uv_rect.u + uv_rect.w) as f32;
        let v1 = (uv_rect.v + uv_rect.h) as f32;
        let bounds = [u0, v0, u1, v1];

        let p00 = world.transform_point3(quad[0]).to_array();
        let p10 = world.transform_point3(quad[1]).to_array();
        let p11 = world.transform_point3(quad[2]).to_array();
        let p01 = world.transform_point3(quad[3]).to_array();
        let n = normal.to_array();

        let v_00 = SkinVertex {
            pos: p00,
            normal: n,
            uv_px: [u0, v0],
            uv_bounds: bounds,
            is_overlay,
        };
        let v_10 = SkinVertex {
            pos: p10,
            normal: n,
            uv_px: [u1, v0],
            uv_bounds: bounds,
            is_overlay,
        };
        let v_11 = SkinVertex {
            pos: p11,
            normal: n,
            uv_px: [u1, v1],
            uv_bounds: bounds,
            is_overlay,
        };
        let v_01 = SkinVertex {
            pos: p01,
            normal: n,
            uv_px: [u0, v1],
            uv_bounds: bounds,
            is_overlay,
        };

        out.extend_from_slice(&[v_00, v_01, v_11, v_00, v_11, v_10]);
    }
}

fn build_floor_grid_vertices() -> Vec<LineVertex> {
    let mut verts = Vec::new();
    let extent = 16;
    let step = 4;
    let minor = [0.09, 0.13, 0.10, 1.0];
    let axis_x = [0.28, 0.14, 0.16, 1.0];
    let axis_z = [0.14, 0.30, 0.20, 1.0];

    for i in (-extent..=extent).step_by(step) {
        let f = i as f32;
        let color_z = if i == 0 { axis_z } else { minor };
        verts.push(LineVertex {
            pos: [f, -0.02, -(extent as f32)],
            color: color_z,
        });
        verts.push(LineVertex {
            pos: [f, -0.02, extent as f32],
            color: color_z,
        });

        let color_x = if i == 0 { axis_x } else { minor };
        verts.push(LineVertex {
            pos: [-(extent as f32), -0.02, f],
            color: color_x,
        });
        verts.push(LineVertex {
            pos: [extent as f32, -0.02, f],
            color: color_x,
        });
    }

    verts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raycast_passes_through_transparent_overlay_only_when_enabled() {
        let mut canvas = SkinCanvas::new_mannequin(SkinModelType::Classic);
        let visibility = [true; 12];
        // Луч прямо в центр передней грани головы (y = 28, z > 0 -> -Z)
        let origin = Vec3::new(0.0, 28.0, 20.0);
        let dir = Vec3::new(0.0, 0.0, -1.0);

        // Для кисти/заливки (skip_transparent_overlay = false) попадает во 2-й слой Hat
        let hit_paint = raycast_skin(
            origin,
            dir,
            SkinModelType::Classic,
            SkinPose::Stand,
            &visibility,
            &canvas,
            false,
        )
        .expect("should hit Hat when painting on visible overlay");
        assert_eq!(hit_paint.box_id, BoxId::Hat);
        assert_eq!(hit_paint.face, FaceDir::Front);

        // Для ластика/пипетки/затемнения (skip_transparent_overlay = true) прозрачная Hat пропускается на Head
        let hit_base = raycast_skin(
            origin,
            dir,
            SkinModelType::Classic,
            SkinPose::Stand,
            &visibility,
            &canvas,
            true,
        )
        .expect("should pass through transparent Hat to Head");
        assert_eq!(hit_base.box_id, BoxId::Head);
        assert_eq!(hit_base.face, FaceDir::Front);

        // Закрасим центральную область передней грани Hat непрозрачным цветом
        for v in 8..16 {
            for u in 40..48 {
                canvas.pixels[(v * SKIN_SIZE + u) as usize] = [255, 0, 0, 255];
            }
        }
        let hit_overlay = raycast_skin(
            origin,
            dir,
            SkinModelType::Classic,
            SkinPose::Stand,
            &visibility,
            &canvas,
            true,
        )
        .expect("should hit opaque Hat");
        assert_eq!(hit_overlay.box_id, BoxId::Hat);
        assert_eq!(hit_overlay.face, FaceDir::Front);
    }
}
