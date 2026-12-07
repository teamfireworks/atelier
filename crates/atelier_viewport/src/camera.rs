use atelier_place::{Place, compound::cframe::CFrameExt as _, number::Narrow};
use glam::{Vec3, vec3};
use rbx_dom_weak::types::CFrame;
use ror::render::{ViewRequest, camera::CameraSpec};

pub struct CameraView {
    pub cframe: CFrame,
    pub fov: f32,
}

impl CameraView {
    const MSAA: u32 = 4;

    pub fn request(&self, ui: &egui::Ui, rect: egui::Rect) -> ViewRequest {
        let scale = ui.ctx().pixels_per_point();
        let position = self.cframe.position;
        let rotation = self.cframe.orientation;

        ViewRequest {
            width: Self::pixels(rect.width() * scale),
            height: Self::pixels(rect.height() * scale),
            camera: CameraSpec::CFrame {
                components: [
                    position.x,
                    position.y,
                    position.z,
                    rotation.x.x,
                    rotation.x.y,
                    rotation.x.z,
                    rotation.y.x,
                    rotation.y.y,
                    rotation.y.z,
                    rotation.z.x,
                    rotation.z.y,
                    rotation.z.z,
                ],
                fov: self.fov,
                near: None,
            },
            msaa: Self::MSAA,
            supersample: 1,
            texture: true,
            ..Default::default()
        }
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "clamped to at least one pixel, viewport sizes fit in u32"
    )]
    fn pixels(points: f32) -> u32 {
        points.round().max(1.0) as u32
    }
}

pub struct Freecam {
    position: Vec3,
    yaw: f32,
    pitch: f32,
    fov: f32,
}

impl Freecam {
    const LOOK_SPEED: f32 = 0.01;
    const MOVE_SPEED: f32 = 80.0;
    const SLOW_MOVE_SPEED: f32 = 20.0;
    const PITCH_LIMIT: f32 = 1.55;
    const DEFAULT_FOV: f32 = 70.0;
    const DEFAULT_POSITION: Vec3 = vec3(0.0, 10.0, 20.0);

    pub fn new(place: &Place) -> Self {
        let camera = place.world().camera;
        let reflection = place.reflection();

        let fov = reflection
            .name_id("FieldOfView")
            .and_then(|name| place.get_as::<f64>(camera, name))
            .map_or(Self::DEFAULT_FOV, Narrow::to_f32);

        let start = reflection
            .name_id("CFrame")
            .and_then(|name| place.get_as::<CFrame>(camera, name));

        match start {
            Some(start) => Self::from_cframe(start, fov),
            None => Self {
                position: Self::DEFAULT_POSITION,
                yaw: 0.0,
                pitch: 0.0,
                fov,
            },
        }
    }

    pub fn from_cframe(start: CFrame, fov: f32) -> Self {
        let affine = start.to_affine();
        let position = Vec3::from(affine.translation);
        let look = -Vec3::from(affine.matrix3.z_axis);

        Self {
            position,
            yaw: (-look.x).atan2(-look.z),
            pitch: look.y.clamp(-1.0, 1.0).asin(),
            fov,
        }
    }

    pub fn update(&mut self, ui: &egui::Ui, response: &egui::Response) -> bool {
        let mut moved = false;

        if response.dragged_by(egui::PointerButton::Secondary) {
            let delta = response.drag_delta();
            self.yaw -= delta.x * Self::LOOK_SPEED;
            self.pitch = (self.pitch - delta.y * Self::LOOK_SPEED)
                .clamp(-Self::PITCH_LIMIT, Self::PITCH_LIMIT);
            moved = true;
        }

        let can_move =
            (response.hovered() || response.dragged()) && !ui.ctx().wants_keyboard_input();

        if can_move {
            let (look, right) = self.axes();
            ui.input(|input| {
                let speed = if input.modifiers.shift {
                    Self::SLOW_MOVE_SPEED
                } else {
                    Self::MOVE_SPEED
                } * input.stable_dt;

                let bindings = [
                    (egui::Key::W, look),
                    (egui::Key::S, -look),
                    (egui::Key::D, right),
                    (egui::Key::A, -right),
                    (egui::Key::E, Vec3::Y),
                    (egui::Key::Space, Vec3::Y),
                    (egui::Key::Q, -Vec3::Y),
                ];

                for (key, direction) in bindings {
                    if input.key_down(key) {
                        self.position += direction * speed;
                        moved = true;
                    }
                }
            });
        }

        if moved {
            ui.ctx().request_repaint();
        }

        moved
    }

    pub fn view(&self) -> CameraView {
        CameraView {
            cframe: self.cframe(),
            fov: self.fov,
        }
    }

    pub fn axes(&self) -> (Vec3, Vec3) {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        (vec3(-sy * cp, sp, -cy * cp), vec3(cy, 0.0, -sy))
    }

    pub fn cframe(&self) -> CFrame {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let rotation = glam::Mat3::from_cols(
            vec3(cy, 0.0, -sy),
            vec3(sy * sp, cp, cy * sp),
            vec3(sy * cp, -sp, cy * cp),
        );
        CFrame::from_affine(&glam::Affine3A::from_mat3_translation(
            rotation,
            self.position,
        ))
    }
}
