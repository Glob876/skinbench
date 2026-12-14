use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkinModelType {
    Classic,
    Slim,
}

impl SkinModelType {
    pub fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic (4px)",
            Self::Slim => "Slim (3px)",
        }
    }

    pub fn arm_width(self) -> u32 {
        match self {
            Self::Classic => 4,
            Self::Slim => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkinPose {
    Stand,
    Walk,
    TPose,
}

impl SkinPose {
    pub fn label(self) -> &'static str {
        match self {
            Self::Stand => "Стоит",
            Self::Walk => "Ходьба",
            Self::TPose => "Т-поза",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BodyPartId {
    Head,
    Torso,
    RightArm,
    LeftArm,
    RightLeg,
    LeftLeg,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SkinLayer {
    Base,
    Overlay,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BoxId {
    Head,
    Hat,
    Torso,
    Jacket,
    RightArm,
    RightSleeve,
    LeftArm,
    LeftSleeve,
    RightLeg,
    RightPant,
    LeftLeg,
    LeftPant,
}

impl BoxId {
    pub const ALL: [BoxId; 12] = [
        BoxId::Head,
        BoxId::Hat,
        BoxId::Torso,
        BoxId::Jacket,
        BoxId::RightArm,
        BoxId::RightSleeve,
        BoxId::LeftArm,
        BoxId::LeftSleeve,
        BoxId::RightLeg,
        BoxId::RightPant,
        BoxId::LeftLeg,
        BoxId::LeftPant,
    ];

    pub fn part(self) -> BodyPartId {
        match self {
            Self::Head | Self::Hat => BodyPartId::Head,
            Self::Torso | Self::Jacket => BodyPartId::Torso,
            Self::RightArm | Self::RightSleeve => BodyPartId::RightArm,
            Self::LeftArm | Self::LeftSleeve => BodyPartId::LeftArm,
            Self::RightLeg | Self::RightPant => BodyPartId::RightLeg,
            Self::LeftLeg | Self::LeftPant => BodyPartId::LeftLeg,
        }
    }

    pub fn layer(self) -> SkinLayer {
        match self {
            Self::Head | Self::Torso | Self::RightArm | Self::LeftArm | Self::RightLeg | Self::LeftLeg => {
                SkinLayer::Base
            }
            Self::Hat
            | Self::Jacket
            | Self::RightSleeve
            | Self::LeftSleeve
            | Self::RightPant
            | Self::LeftPant => SkinLayer::Overlay,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Head => "Голова",
            Self::Hat => "Шляпа",
            Self::Torso => "Торс",
            Self::Jacket => "Куртка",
            Self::RightArm => "Пр. рука",
            Self::RightSleeve => "Пр. рукав",
            Self::LeftArm => "Лв. рука",
            Self::LeftSleeve => "Лв. рукав",
            Self::RightLeg => "Пр. нога",
            Self::RightPant => "Пр. штанина",
            Self::LeftLeg => "Лв. нога",
            Self::LeftPant => "Лв. штанина",
        }
    }

    pub fn mirror_partner(self) -> BoxId {
        match self {
            Self::RightArm => Self::LeftArm,
            Self::LeftArm => Self::RightArm,
            Self::RightSleeve => Self::LeftSleeve,
            Self::LeftSleeve => Self::RightSleeve,
            Self::RightLeg => Self::LeftLeg,
            Self::LeftLeg => Self::RightLeg,
            Self::RightPant => Self::LeftPant,
            Self::LeftPant => Self::RightPant,
            other => other,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceDir {
    Front,
    Back,
    Right,
    Left,
    Top,
    Bottom,
}

impl FaceDir {
    pub const ALL: [FaceDir; 6] = [
        FaceDir::Front,
        FaceDir::Back,
        FaceDir::Right,
        FaceDir::Left,
        FaceDir::Top,
        FaceDir::Bottom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Front => "Перед",
            Self::Back => "Зад",
            Self::Right => "Пр. бок",
            Self::Left => "Лв. бок",
            Self::Top => "Верх",
            Self::Bottom => "Низ",
        }
    }

    pub fn local_normal(self) -> Vec3 {
        match self {
            Self::Front => Vec3::Z,
            Self::Back => Vec3::NEG_Z,
            Self::Right => Vec3::NEG_X,
            Self::Left => Vec3::X,
            Self::Top => Vec3::Y,
            Self::Bottom => Vec3::NEG_Y,
        }
    }
}

/// Прямоугольник UV одной грани на текстуре 64x64 (в целых пикселях).
#[derive(Clone, Copy, Debug)]
pub struct FaceUvRect {
    pub box_id: BoxId,
    pub face: FaceDir,
    pub u: u32,
    pub v: u32,
    pub w: u32,
    pub h: u32,
}

impl FaceUvRect {
    pub fn contains(self, x: u32, y: u32) -> bool {
        x >= self.u && x < self.u + self.w && y >= self.v && y < self.v + self.h
    }
}

/// Геометрическое описание одного элемента (бокса) модели Minecraft-скина.
#[derive(Clone, Copy, Debug)]
pub struct BoxDef {
    pub id: BoxId,
    pub size_px: [u32; 3],
    pub inflate: f32,
    pub pivot: Vec3,
    pub local_min: Vec3,
    pub local_max: Vec3,
    pub uv_origin: [u32; 2],
}

impl BoxDef {
    pub fn face_uv(&self, face: FaceDir) -> FaceUvRect {
        let [u, v] = self.uv_origin;
        let [w, h, d] = self.size_px;
        match face {
            FaceDir::Top => FaceUvRect {
                box_id: self.id,
                face,
                u: u + d,
                v,
                w,
                h: d,
            },
            FaceDir::Bottom => FaceUvRect {
                box_id: self.id,
                face,
                u: u + d + w,
                v,
                w,
                h: d,
            },
            FaceDir::Right => FaceUvRect {
                box_id: self.id,
                face,
                u,
                v: v + d,
                w: d,
                h,
            },
            FaceDir::Front => FaceUvRect {
                box_id: self.id,
                face,
                u: u + d,
                v: v + d,
                w,
                h,
            },
            FaceDir::Left => FaceUvRect {
                box_id: self.id,
                face,
                u: u + d + w,
                v: v + d,
                w: d,
                h,
            },
            FaceDir::Back => FaceUvRect {
                box_id: self.id,
                face,
                u: u + d + w + d,
                v: v + d,
                w,
                h,
            },
        }
    }

    /// Возвращает [p00, p10, p11, p01] в локальных координатах бокса (уже с учётом inflate).
    pub fn face_quad_local(&self, face: FaceDir) -> [Vec3; 4] {
        let min = self.local_min - Vec3::splat(self.inflate);
        let max = self.local_max + Vec3::splat(self.inflate);

        match face {
            FaceDir::Front => [
                Vec3::new(min.x, max.y, max.z),
                Vec3::new(max.x, max.y, max.z),
                Vec3::new(max.x, min.y, max.z),
                Vec3::new(min.x, min.y, max.z),
            ],
            FaceDir::Back => [
                Vec3::new(max.x, max.y, min.z),
                Vec3::new(min.x, max.y, min.z),
                Vec3::new(min.x, min.y, min.z),
                Vec3::new(max.x, min.y, min.z),
            ],
            FaceDir::Right => [
                Vec3::new(min.x, max.y, min.z),
                Vec3::new(min.x, max.y, max.z),
                Vec3::new(min.x, min.y, max.z),
                Vec3::new(min.x, min.y, min.z),
            ],
            FaceDir::Left => [
                Vec3::new(max.x, max.y, max.z),
                Vec3::new(max.x, max.y, min.z),
                Vec3::new(max.x, min.y, min.z),
                Vec3::new(max.x, min.y, max.z),
            ],
            FaceDir::Top => [
                Vec3::new(min.x, max.y, min.z),
                Vec3::new(max.x, max.y, min.z),
                Vec3::new(max.x, max.y, max.z),
                Vec3::new(min.x, max.y, max.z),
            ],
            FaceDir::Bottom => [
                Vec3::new(min.x, min.y, max.z),
                Vec3::new(max.x, min.y, max.z),
                Vec3::new(max.x, min.y, min.z),
                Vec3::new(min.x, min.y, min.z),
            ],
        }
    }

    /// Матрица трансформации бокса в мировое пространство сцены с учётом позы.
    pub fn world_transform(&self, pose: SkinPose) -> Mat4 {
        let rotation = part_pose_rotation(self.id.part(), pose);
        Mat4::from_translation(self.pivot) * rotation
    }
}

fn part_pose_rotation(part: BodyPartId, pose: SkinPose) -> Mat4 {
    match pose {
        SkinPose::Stand => Mat4::IDENTITY,
        SkinPose::Walk => {
            let angle = 28.0_f32.to_radians();
            match part {
                BodyPartId::RightArm => Mat4::from_rotation_x(-angle),
                BodyPartId::LeftArm => Mat4::from_rotation_x(angle),
                BodyPartId::RightLeg => Mat4::from_rotation_x(angle),
                BodyPartId::LeftLeg => Mat4::from_rotation_x(-angle),
                BodyPartId::Head => Mat4::from_rotation_y(6.0_f32.to_radians()),
                BodyPartId::Torso => Mat4::IDENTITY,
            }
        }
        SkinPose::TPose => {
            let spread = 78.0_f32.to_radians();
            match part {
                BodyPartId::RightArm => Mat4::from_rotation_z(-spread),
                BodyPartId::LeftArm => Mat4::from_rotation_z(spread),
                _ => Mat4::IDENTITY,
            }
        }
    }
}

/// Возвращает полный список 12 боксов модели игрока.
pub fn build_skin_boxes(model: SkinModelType) -> [BoxDef; 12] {
    let arm_w = model.arm_width();
    let arm_half = arm_w as f32 * 0.5;
    let right_arm_center_x = -4.0 - arm_half;
    let left_arm_center_x = 4.0 + arm_half;

    [
        BoxDef {
            id: BoxId::Head,
            size_px: [8, 8, 8],
            inflate: 0.0,
            pivot: Vec3::new(0.0, 24.0, 0.0),
            local_min: Vec3::new(-4.0, 0.0, -4.0),
            local_max: Vec3::new(4.0, 8.0, 4.0),
            uv_origin: [0, 0],
        },
        BoxDef {
            id: BoxId::Hat,
            size_px: [8, 8, 8],
            inflate: 0.5,
            pivot: Vec3::new(0.0, 24.0, 0.0),
            local_min: Vec3::new(-4.0, 0.0, -4.0),
            local_max: Vec3::new(4.0, 8.0, 4.0),
            uv_origin: [32, 0],
        },
        BoxDef {
            id: BoxId::Torso,
            size_px: [8, 12, 4],
            inflate: 0.0,
            pivot: Vec3::new(0.0, 24.0, 0.0),
            local_min: Vec3::new(-4.0, -12.0, -2.0),
            local_max: Vec3::new(4.0, 0.0, 2.0),
            uv_origin: [16, 16],
        },
        BoxDef {
            id: BoxId::Jacket,
            size_px: [8, 12, 4],
            inflate: 0.25,
            pivot: Vec3::new(0.0, 24.0, 0.0),
            local_min: Vec3::new(-4.0, -12.0, -2.0),
            local_max: Vec3::new(4.0, 0.0, 2.0),
            uv_origin: [16, 32],
        },
        BoxDef {
            id: BoxId::RightArm,
            size_px: [arm_w, 12, 4],
            inflate: 0.0,
            pivot: Vec3::new(right_arm_center_x, 22.0, 0.0),
            local_min: Vec3::new(-arm_half, -10.0, -2.0),
            local_max: Vec3::new(arm_half, 2.0, 2.0),
            uv_origin: [40, 16],
        },
        BoxDef {
            id: BoxId::RightSleeve,
            size_px: [arm_w, 12, 4],
            inflate: 0.25,
            pivot: Vec3::new(right_arm_center_x, 22.0, 0.0),
            local_min: Vec3::new(-arm_half, -10.0, -2.0),
            local_max: Vec3::new(arm_half, 2.0, 2.0),
            uv_origin: [40, 32],
        },
        BoxDef {
            id: BoxId::LeftArm,
            size_px: [arm_w, 12, 4],
            inflate: 0.0,
            pivot: Vec3::new(left_arm_center_x, 22.0, 0.0),
            local_min: Vec3::new(-arm_half, -10.0, -2.0),
            local_max: Vec3::new(arm_half, 2.0, 2.0),
            uv_origin: [32, 48],
        },
        BoxDef {
            id: BoxId::LeftSleeve,
            size_px: [arm_w, 12, 4],
            inflate: 0.25,
            pivot: Vec3::new(left_arm_center_x, 22.0, 0.0),
            local_min: Vec3::new(-arm_half, -10.0, -2.0),
            local_max: Vec3::new(arm_half, 2.0, 2.0),
            uv_origin: [48, 48],
        },
        BoxDef {
            id: BoxId::RightLeg,
            size_px: [4, 12, 4],
            inflate: 0.0,
            pivot: Vec3::new(-2.0, 12.0, 0.0),
            local_min: Vec3::new(-2.0, -12.0, -2.0),
            local_max: Vec3::new(2.0, 0.0, 2.0),
            uv_origin: [0, 16],
        },
        BoxDef {
            id: BoxId::RightPant,
            size_px: [4, 12, 4],
            inflate: 0.25,
            pivot: Vec3::new(-2.0, 12.0, 0.0),
            local_min: Vec3::new(-2.0, -12.0, -2.0),
            local_max: Vec3::new(2.0, 0.0, 2.0),
            uv_origin: [0, 32],
        },
        BoxDef {
            id: BoxId::LeftLeg,
            size_px: [4, 12, 4],
            inflate: 0.0,
            pivot: Vec3::new(2.0, 12.0, 0.0),
            local_min: Vec3::new(-2.0, -12.0, -2.0),
            local_max: Vec3::new(2.0, 0.0, 2.0),
            uv_origin: [16, 48],
        },
        BoxDef {
            id: BoxId::LeftPant,
            size_px: [4, 12, 4],
            inflate: 0.25,
            pivot: Vec3::new(2.0, 12.0, 0.0),
            local_min: Vec3::new(-2.0, -12.0, -2.0),
            local_max: Vec3::new(2.0, 0.0, 2.0),
            uv_origin: [0, 48],
        },
    ]
}

/// Находит грань UV, которой принадлежит пиксель (u, v).
pub fn find_face_at_uv(u: u32, v: u32, model: SkinModelType) -> Option<FaceUvRect> {
    let boxes = build_skin_boxes(model);
    for box_def in &boxes {
        for face in FaceDir::ALL {
            let rect = box_def.face_uv(face);
            if rect.contains(u, v) {
                return Some(rect);
            }
        }
    }
    None
}

/// Находит все пиксели одной и той же части (всех граней бокса).
pub fn box_uv_bounds(box_id: BoxId, model: SkinModelType) -> [FaceUvRect; 6] {
    let boxes = build_skin_boxes(model);
    let box_def = boxes.iter().find(|b| b.id == box_id).expect("valid BoxId");
    [
        box_def.face_uv(FaceDir::Front),
        box_def.face_uv(FaceDir::Back),
        box_def.face_uv(FaceDir::Right),
        box_def.face_uv(FaceDir::Left),
        box_def.face_uv(FaceDir::Top),
        box_def.face_uv(FaceDir::Bottom),
    ]
}

/// Возвращает симметричный по оси X пиксель для инструмента «Зеркало X».
pub fn mirror_pixel_x(u: u32, v: u32, model: SkinModelType) -> Option<(u32, u32)> {
    let src_rect = find_face_at_uv(u, v, model)?;
    let local_x = u - src_rect.u;
    let local_y = v - src_rect.v;

    let partner_box_id = src_rect.box_id.mirror_partner();
    let partner_face = match src_rect.face {
        FaceDir::Right => FaceDir::Left,
        FaceDir::Left => FaceDir::Right,
        other => other,
    };

    let boxes = build_skin_boxes(model);
    let partner_box = boxes.iter().find(|b| b.id == partner_box_id)?;
    let dst_rect = partner_box.face_uv(partner_face);

    let mirror_x = dst_rect.w.saturating_sub(1).saturating_sub(local_x);
    let dst_u = dst_rect.u + mirror_x;
    let dst_v = dst_rect.v + local_y;

    if dst_u < 64 && dst_v < 64 {
        Some((dst_u, dst_v))
    } else {
        None
    }
}

/// Области боксов для подсветки на 2D UV-холсте.
pub struct UvRegionSummary {
    pub box_id: BoxId,
    pub u: u32,
    pub v: u32,
    pub w: u32,
    pub h: u32,
    pub short_name: &'static str,
}

pub fn uv_region_summaries(model: SkinModelType) -> Vec<UvRegionSummary> {
    let boxes = build_skin_boxes(model);
    boxes
        .iter()
        .map(|b| {
            let [w, h, d] = b.size_px;
            let total_w = 2 * d + 2 * w;
            let total_h = d + h;
            let short_name = match b.id {
                BoxId::Head => "Голова",
                BoxId::Hat => "Шляпа",
                BoxId::Torso => "Торс",
                BoxId::Jacket => "Куртка",
                BoxId::RightArm => "П.Рука",
                BoxId::RightSleeve => "П.Рукав",
                BoxId::LeftArm => "Л.Рука",
                BoxId::LeftSleeve => "Л.Рукав",
                BoxId::RightLeg => "П.Нога",
                BoxId::RightPant => "П.Штан",
                BoxId::LeftLeg => "Л.Нога",
                BoxId::LeftPant => "Л.Штан",
            };
            UvRegionSummary {
                box_id: b.id,
                u: b.uv_origin[0],
                v: b.uv_origin[1],
                w: total_w,
                h: total_h,
                short_name,
            }
        })
        .collect()
}

/// Конвертирует старый формат 64x32 в современный 64x64 с переносом левой руки и левой ноги.
pub fn convert_64x32_to_64x64(src: &[[u8; 4]]) -> Vec<[u8; 4]> {
    let mut dst = vec![[0, 0, 0, 0]; 64 * 64];
    for y in 0..32 {
        for x in 0..64 {
            dst[y * 64 + x] = src[y * 64 + x];
        }
    }

    // Копируем правую ногу -> левую ногу и правую руку -> левую руку с зеркалированием граней
    let boxes = build_skin_boxes(SkinModelType::Classic);
    let pairs = [
        (BoxId::RightLeg, BoxId::LeftLeg),
        (BoxId::RightArm, BoxId::LeftArm),
    ];

    for (src_id, dst_id) in pairs {
        let src_box = boxes.iter().find(|b| b.id == src_id).unwrap();
        let dst_box = boxes.iter().find(|b| b.id == dst_id).unwrap();
        for face in FaceDir::ALL {
            let s_rect = src_box.face_uv(face);
            let target_face = match face {
                FaceDir::Right => FaceDir::Left,
                FaceDir::Left => FaceDir::Right,
                other => other,
            };
            let d_rect = dst_box.face_uv(target_face);
            for ly in 0..s_rect.h {
                for lx in 0..s_rect.w {
                    let su = s_rect.u + lx;
                    let sv = s_rect.v + ly;
                    let du = d_rect.u + (d_rect.w - 1 - lx);
                    let dv = d_rect.v + ly;
                    dst[(dv * 64 + du) as usize] = src[(sv * 64 + su) as usize];
                }
            }
        }
    }

    dst
}

/// Генерирует минималистичный базовый манекен скина (чтобы модель была сразу читаемой).
pub fn generate_mannequin_skin(model: SkinModelType) -> Vec<[u8; 4]> {
    let mut pixels = vec![[0, 0, 0, 0]; 64 * 64];
    let boxes = build_skin_boxes(model);

    let fill_rect = |buf: &mut Vec<[u8; 4]>, r: FaceUvRect, color: [u8; 4], shade_border: bool| {
        for ly in 0..r.h {
            for lx in 0..r.w {
                let is_edge = lx == 0 || ly == 0 || lx + 1 == r.w || ly + 1 == r.h;
                let mut c = color;
                if shade_border && is_edge {
                    c[0] = c[0].saturating_sub(14);
                    c[1] = c[1].saturating_sub(14);
                    c[2] = c[2].saturating_sub(14);
                }
                let u = r.u + lx;
                let v = r.v + ly;
                buf[(v * 64 + u) as usize] = c;
            }
        }
    };

    for b in &boxes {
        if b.id.layer() == SkinLayer::Overlay {
            continue;
        }
        let base_color = match b.id.part() {
            BodyPartId::Head => [216, 178, 152, 255],
            BodyPartId::Torso => [64, 114, 156, 255],
            BodyPartId::RightArm | BodyPartId::LeftArm => [198, 160, 134, 255],
            BodyPartId::RightLeg | BodyPartId::LeftLeg => [52, 58, 74, 255],
        };
        for face in FaceDir::ALL {
            let rect = b.face_uv(face);
            let mut face_color = base_color;
            // Рукава футболки на верхней трети рук
            if matches!(b.id.part(), BodyPartId::RightArm | BodyPartId::LeftArm) {
                fill_rect(&mut pixels, rect, face_color, true);
                if matches!(face, FaceDir::Front | FaceDir::Back | FaceDir::Left | FaceDir::Right | FaceDir::Top) {
                    let sleeve_h = if face == FaceDir::Top { rect.h } else { 4 };
                    for ly in 0..sleeve_h {
                        for lx in 0..rect.w {
                            let is_edge = lx == 0 || ly == 0 || lx + 1 == rect.w;
                            let mut sc: [u8; 4] = [64, 114, 156, 255];
                            if is_edge {
                                sc[0] = sc[0].saturating_sub(14);
                                sc[1] = sc[1].saturating_sub(14);
                                sc[2] = sc[2].saturating_sub(14);
                            }
                            pixels[((rect.v + ly) * 64 + rect.u + lx) as usize] = sc;
                        }
                    }
                }
                continue;
            }

            if face == FaceDir::Bottom {
                face_color = [
                    face_color[0].saturating_sub(24),
                    face_color[1].saturating_sub(24),
                    face_color[2].saturating_sub(24),
                    255,
                ];
            }
            fill_rect(&mut pixels, rect, face_color, true);
        }
    }

    // Волосы и простые глаза на голове, чтобы сразу было понятно где перед/зад
    let head_box = boxes.iter().find(|b| b.id == BoxId::Head).unwrap();
    let head_top = head_box.face_uv(FaceDir::Top);
    let hair = [58, 44, 36, 255];
    fill_rect(&mut pixels, head_top, hair, false);

    let head_back = head_box.face_uv(FaceDir::Back);
    fill_rect(&mut pixels, head_back, hair, false);

    for side_face in [FaceDir::Left, FaceDir::Right] {
        let r = head_box.face_uv(side_face);
        for ly in 0..3 {
            for lx in 0..r.w {
                pixels[((r.v + ly) * 64 + r.u + lx) as usize] = hair;
            }
        }
    }

    let head_front = head_box.face_uv(FaceDir::Front);
    for lx in 0..head_front.w {
        pixels[(head_front.v * 64 + head_front.u + lx) as usize] = hair;
    }
    // Глаза
    let white = [240, 240, 245, 255];
    let iris = [62, 108, 178, 255];
    let fx = head_front.u;
    let fy = head_front.v;
    pixels[((fy + 4) * 64 + fx + 1) as usize] = white;
    pixels[((fy + 4) * 64 + fx + 2) as usize] = iris;
    pixels[((fy + 4) * 64 + fx + 5) as usize] = iris;
    pixels[((fy + 4) * 64 + fx + 6) as usize] = white;

    // Ботинки внизу ног
    for leg_id in [BoxId::RightLeg, BoxId::LeftLeg] {
        let leg = boxes.iter().find(|b| b.id == leg_id).unwrap();
        let shoe = [34, 36, 42, 255];
        for face in [FaceDir::Front, FaceDir::Back, FaceDir::Left, FaceDir::Right] {
            let r = leg.face_uv(face);
            for ly in (r.h - 2)..r.h {
                for lx in 0..r.w {
                    pixels[((r.v + ly) * 64 + r.u + lx) as usize] = shoe;
                }
            }
        }
        let bottom = leg.face_uv(FaceDir::Bottom);
        fill_rect(&mut pixels, bottom, [24, 24, 30, 255], false);
    }

    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uv_faces_do_not_overlap_within_64x64() {
        for model in [SkinModelType::Classic, SkinModelType::Slim] {
            let mut owner = vec![None::<(BoxId, FaceDir)>; 64 * 64];
            for b in build_skin_boxes(model) {
                for face in FaceDir::ALL {
                    let r = b.face_uv(face);
                    assert!(r.u + r.w <= 64 && r.v + r.h <= 64);
                    for y in r.v..(r.v + r.h) {
                        for x in r.u..(r.u + r.w) {
                            let idx = (y * 64 + x) as usize;
                            assert!(
                                owner[idx].is_none(),
                                "Overlap at ({x}, {y}) for {:?} {:?}",
                                b.id,
                                face
                            );
                            owner[idx] = Some((b.id, face));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn mirror_pixel_maps_arms_and_head_symmetrically() {
        // Центр головы: передняя грань (8..16, 8..16), x=9 -> x=14
        let m_head = mirror_pixel_x(9, 10, SkinModelType::Classic).unwrap();
        assert_eq!(m_head, (14, 10));

        // Внешняя сторона правой руки (40..44, 20..32) <-> внешняя левой (40..44, 52..64)
        let m_arm = mirror_pixel_x(40, 22, SkinModelType::Classic).unwrap();
        assert_eq!(m_arm, (43, 54));
        let back_arm = mirror_pixel_x(m_arm.0, m_arm.1, SkinModelType::Classic).unwrap();
        assert_eq!(back_arm, (40, 22));
    }

    #[test]
    fn upgrade_64x32_copies_limbs() {
        let mut old = vec![[0, 0, 0, 0]; 64 * 32];
        // Красный пиксель на переде правой ноги (4, 20)
        old[20 * 64 + 4] = [255, 0, 0, 255];
        let upgraded = convert_64x32_to_64x64(&old);
        // На переде левой ноги (20..24, 52..64) должен отразиться в (23, 52)
        assert_eq!(upgraded[52 * 64 + 23], [255, 0, 0, 255]);
    }
}
