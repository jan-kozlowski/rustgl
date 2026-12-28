use crate::{scene::Scene, utilities::get_gl_proc_addresses};
use glfw::{
    Action, Context, Error, Glfw, GlfwReceiver, Key, Modifiers, MouseButton, PWindow, Scancode,
    WindowEvent,
};

#[macro_use]
mod utilities;
mod math;
mod scene;

struct App {
    scene: Scene,
    redraw: bool,
    glfw: Glfw,
    window: PWindow,
    events: GlfwReceiver<(f64, WindowEvent)>,
}

fn my_glfw_error_handler(error: Error, description: String) {
    exit_on_error!("{description}");
}

impl App {
    fn init() -> Self {
        let Ok(mut glfw) = glfw::init(my_glfw_error_handler) else {
            exit_on_error!("failed to init glfw");
        };
        let Some((mut window, events)) =
            glfw.create_window(480, 360, "GLFW App", glfw::WindowMode::Windowed)
        else {
            exit_on_error!("failed to create window")
        };
        window.make_current();
        get_gl_proc_addresses(&mut window, 4, 2);

        window.set_framebuffer_size_polling(true);
        window.set_refresh_polling(true);
        window.set_key_polling(true);
        window.set_char_mods_polling(true);
        window.set_mouse_button_polling(true);
        window.set_cursor_pos_polling(true);

        let (width, height) = window.get_framebuffer_size();
        let mut app = Self {
            scene: Scene::init_my_world(width, height),
            redraw: true,
            glfw,
            window,
            events,
        };
        app.reshape(width, height);
        app
    }

    fn handle_event(&mut self, event: WindowEvent) {
        match event {
            WindowEvent::FramebufferSize(width, height) => self.reshape(width, height),
            WindowEvent::Refresh => self.display(),
            WindowEvent::Key(key, scancode, action, mods) => {
                self.keyboard(key, scancode, action, mods)
            }
            WindowEvent::Char(charcode) => self.char(charcode),
            WindowEvent::MouseButton(button, action, mods) => self.mouse(button, action, mods),
            WindowEvent::CursorPos(x, y) => self.motion(x, y),
            _ => {}
        }
    }

    fn message_loop(&mut self) {
        while !self.window.should_close() {
            self.glfw.wait_events();
            let events: Vec<_> = glfw::flush_messages(&self.events).collect();
            for (_, event) in events {
                self.handle_event(event);
            }

            if self.redraw {
                self.redraw();
            }
        }
    }

    fn reshape(&mut self, width: i32, height: i32) {
        self.scene.resize_my_world(width, height);
        self.redraw = true;
    }

    fn redraw(&mut self) {
        self.redraw = false;
        self.window.swap_buffers();
    }

    fn keyboard(&mut self, key: Key, scancode: Scancode, action: Action, mods: Modifiers) {
        if matches!(action, Action::Press | Action::Release) {
            match key {
                Key::Escape => {
                    self.window.set_should_close(true);
                }
                _ => {}
            }
        }
    }

    fn display(&mut self) {
        self.redraw = true;
    }

    fn char(&mut self, charcode: char) {}

    fn mouse(&mut self, button: MouseButton, action: Action, mods: Modifiers) {}

    fn motion(&mut self, x: f64, y: f64) {}

    fn cleanup(&mut self) {
        self.scene.delete_my_world();
        // self.window.delete();
        // glfwTerminate();
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.cleanup();
    }
}

fn main() {
    App::init().message_loop();
}
