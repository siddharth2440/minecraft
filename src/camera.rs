use glfw::{Action, Key};

pub struct Camera {
    pub camera_position: glm::Vec3,
    movement_speed: f32,

    last_x: f32,
    last_y: f32,

    mouse_senstivity: f32,
    first_mouse: bool,
    yaw: f32,
    pitch: f32,
}

impl Camera {
    pub fn new() -> Self {
        Self {
            camera_position: glm::vec3(0.0, 0.0, 3.0),
            movement_speed: 5.0,

            last_x: 0.0,
            last_y: 0.0,
            mouse_senstivity: 0.05,
            first_mouse: true,
            yaw: -89.0,
            pitch: 0.0,
        }
    }

    pub fn handle_keyboard_event(&mut self, window: &mut glfw::Window, deltatime: f32) {
        if window.get_key(Key::Escape) == Action::Press {
            window.set_should_close(true);
            return;
        }

        let movement_velocity = self.movement_speed * deltatime;

        let front = self.get_front();
        let right = self.get_right();

        if window.get_key(Key::W) == Action::Press {
            self.camera_position = self.camera_position + (front * movement_velocity);
        }

        if window.get_key(Key::A) == Action::Press {
            self.camera_position = self.camera_position - (right * movement_velocity);
        }

        if window.get_key(Key::S) == Action::Press {
            self.camera_position = self.camera_position - (front * movement_velocity);
        }

        if window.get_key(Key::D) == Action::Press {
            self.camera_position = self.camera_position + (right * movement_velocity);
        }

        if window.get_key(Key::LeftShift) == Action::Press {
            self.camera_position.y = self.camera_position.y + deltatime;
        }

        if window.get_key(Key::Space) == Action::Press {
            self.camera_position.y = self.camera_position.y - deltatime;
        }
    }

    pub fn handle_mouse_input(&mut self, x: f32, y: f32) {
        if self.first_mouse {
            self.last_x = x;
            self.last_y = y;

            self.first_mouse = false;
            return;
        }

        let xoffset = x - self.last_x;
        let yoffset = self.last_y - y;

        self.last_x = x;
        self.last_y = y;

        self.pitch += yoffset * self.mouse_senstivity;
        self.yaw += xoffset * self.mouse_senstivity;

        self.pitch = self.pitch.min(89.0).max(-89.0); // clamp it!
    }

    pub fn get_front(&self) -> glm::Vec3 {
        return glm::normalize(glm::vec3(
            self.yaw.to_radians().cos(),
            self.pitch.to_radians().sin(),
            self.yaw.to_radians().sin(),
        ));
    }

    fn get_right(&self) -> glm::Vec3 {
        return glm::normalize(glm::vec3(
            -self.yaw.to_radians().sin(),
            0.0,
            self.yaw.to_radians().cos(),
        ));
    }
}
