use crate::{camera::Camera, renderer::Renderer, world::World};
use anyhow::anyhow;
use glfw::{Action, Context, GlfwReceiver, Key, WindowEvent, WindowHint, fail_on_errors};
use glm::ext::perspective;
use std::{env, ffi::c_void};

mod block;
mod camera;
mod chunk;
mod renderer;
mod textures;
mod vertex;
mod world;

fn main() -> anyhow::Result<()> {
    let smoke = env::args().any(|arg| arg == "--smoke");
    let mut glfw_init = match glfw::init(fail_on_errors!()) {
        Ok(glfw) => glfw,
        Err(glfw_init_err) => {
            return Err(anyhow!("Error: {glfw_init_err}"));
        }
    };

    glfw_init.window_hint(WindowHint::OpenGlForwardCompat(true));
    glfw_init.window_hint(WindowHint::ContextVersion(3, 3));
    glfw_init.window_hint(WindowHint::OpenGlDebugContext(true));
    glfw_init.window_hint(WindowHint::OpenGlProfile(glfw::OpenGlProfileHint::Core));
    glfw_init.window_hint(WindowHint::DoubleBuffer(true));

    let (mut pwindow, glfw_receiver) =
        match glfw_init.create_window(1200, 800, "little minecraft", glfw::WindowMode::Windowed) {
            Some((pwin, rcvr)) => (pwin, rcvr),
            None => {
                return Err(anyhow!("Error: Couldn't open a Window"));
            }
        };

    pwindow.make_current();
    pwindow.set_key_polling(true);
    pwindow.set_resizable(true);
    pwindow.set_cursor_mode(glfw::CursorMode::Disabled);
    pwindow.set_cursor_pos_polling(true);
    pwindow.set_framebuffer_size_polling(true);
    pwindow.set_resizable(true);

    // Load OpenGL Function Pointers.
    gl::load_with(|sym| {
        pwindow
            .get_proc_address(sym)
            .map(|f| f as *const c_void)
            .unwrap_or(std::ptr::null())
    });

    let mut world = World::new();
    let mut renderer = Renderer::new();
    let mut camera = Camera::new();

    let mut lasttime: f64 = 0.0;

    while !pwindow.should_close() {
        glfw_init.poll_events();

        while let Some((_, window_event)) = GlfwReceiver::receive(&glfw_receiver) {
            match window_event {
                WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                    pwindow.set_should_close(true);
                }
                WindowEvent::CursorPos(x, y) => {
                    camera.handle_mouse_input(x as f32, y as f32);
                }
                _ => {
                    eprintln!("Unhandled Window Event.");
                }
            }
        }
        let currenttime = glfw_init.get_time();
        let deltatime = (currenttime - lasttime).min(0.1) as f32;
        lasttime = currenttime;

        camera.handle_keyboard_event(&mut pwindow, deltatime);
        world.follow(&mut camera.camera_position);
        renderer.sync(&world);
        let (w, h) = pwindow.get_framebuffer_size();
        if w == 0 || h == 0 {
            glfw_init.wait_events_timeout(0.25);
            continue;
        }
        let projection = perspective(48_f32.to_radians(), w as f32 / h as f32, 0.1, 100.0);
        let view = glm::ext::look_at(
            camera.camera_position,
            camera.camera_position + camera.get_front(),
            glm::vec3(0.0, 1.0, 0.0),
        );

        renderer.draw(w, h, projection * view, camera.camera_position);
        if smoke {
            renderer::check_frame(w, h);
            return Ok(());
        }

        pwindow.swap_buffers();
        glfw_init.wait_events_timeout(0.25);
    }

    return Ok(());
}
