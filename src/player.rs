use std::f32::consts::PI;

use cgmath::{num_traits::Inv, *};

use crate::terrain::Terrain;

pub struct Player {
    pub pos: Vector3<f32>,
    pub cam: Camera,
    pub speed: f32,
}

impl Player {
    pub fn new(cam: Camera, speed: f32) -> Self {
        Self {
            pos: cam.pos,
            cam,
            speed,
        }
    }

    pub fn update(&mut self) {
        self.pos = self.cam.pos;
        self.cam.update();
    }

    pub fn step_forward(&mut self) {
        self.cam.translate(self.cam.look() * self.speed);
    }
    pub fn step_backward(&mut self) {
        self.cam.translate(self.cam.look() * -self.speed);
    }
    pub fn step_right(&mut self) {
        self.cam
            .translate(self.cam.look().cross(Vector3::unit_y()) * -self.speed);
    }
    pub fn step_left(&mut self) {
        self.cam
            .translate(self.cam.look().cross(Vector3::unit_y()) * self.speed);
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Constants {
    view: [[f32; 4]; 4],
    projection: [[f32; 4]; 4],
    model: [[f32; 4]; 4],
    cam_pos: [f32; 4],
}

impl Constants {
    pub fn new(
        view: Matrix4<f32>,
        projection: Matrix4<f32>,
        model: Matrix4<f32>,
        cam_pos: Vector3<f32>,
    ) -> Self {
        let tview: [[f32; 4]; 4] = view.into();
        let tprojection: [[f32; 4]; 4] = projection.into();
        let tmodel: [[f32; 4]; 4] = model.into();
        let tcam_pos: [f32; 4] = [cam_pos.x, cam_pos.y, cam_pos.z, 1.0];
        Self {
            view: tview,
            projection: tprojection,
            model: tmodel,
            cam_pos: tcam_pos,
        }
    }
}

pub struct Camera {
    pub pos: Vector3<f32>,
    target_pos: Vector3<f32>,
    pub pitch: Rad<f32>,
    target_pitch: f32,
    pub yaw: Rad<f32>,
    target_yaw: f32,
    pub speed: f32,
    pub projection: Matrix4<f32>,
    pub view: Matrix4<f32>,
    pub aspect: f32,
    pub lerp_rotation: f32,
    pub lerp_translation: f32,
}

impl Camera {
    pub fn new(
        pos: Vector3<f32>,
        speed: f32,
        aspect: f32,
        lerp_rotation: f32,
        lerp_translation: f32,
    ) -> Self {
        Self {
            pos,
            target_pos: pos,
            pitch: Rad(0.0),
            target_pitch: 0.0,
            yaw: Rad(0.0),
            target_yaw: 0.0,
            speed,
            projection: Matrix4::zero(),
            view: Matrix4::zero(),
            aspect,
            lerp_rotation,
            lerp_translation,
        }
    }

    pub fn look(&self) -> Vector3<f32> {
        Vector3::new(
            self.pitch.0.cos() * self.yaw.0.cos(),
            self.pitch.0.sin(),
            self.pitch.0.cos() * self.yaw.0.sin(),
        )
        .normalize()
    }

    pub fn cview(&mut self) {
        self.view = Matrix4::look_to_rh(Point3::from_vec(self.pos), self.look(), Vector3::unit_y());
        if self.projection.is_zero() {
            self.projection = perspective(Deg(70.0), self.aspect, 0.01, 1000.0)
        }
    }

    pub fn rotate(&mut self, m_pitch: f32, m_yaw: f32) {
        self.target_pitch -= m_pitch * self.speed * self.aspect.inv();
        self.target_yaw += m_yaw * self.speed * self.aspect;
    }

    pub fn translate(&mut self, t_pos: Vector3<f32>) {
        self.target_pos += t_pos;
    }

    pub fn update(&mut self) {
        self.yaw = Rad(self.yaw.0 + (self.target_yaw - self.yaw.0) * self.lerp_rotation);
        self.pitch = Rad(self.pitch.0 + (self.target_pitch - self.pitch.0) * self.lerp_rotation);
        let delta = self.target_pos - self.pos;
        self.pos += delta * self.lerp_translation;

        let pcap = Rad(89.0 * PI / 180.0);
        if self.pitch < -pcap {
            self.pitch = -pcap
        } else if self.pitch > pcap {
            self.pitch = pcap
        }
    }

    pub fn update_aspect(&mut self, new_aspect: f32) {
        self.aspect = new_aspect;
    }
}
