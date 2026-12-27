use glfw::{Action, Context, Error, Glfw, Key, Modifiers, PWindow, Scancode, Window, WindowEvent};

use crate::scene::Scene;

#[macro_use]
mod utilities;
mod math;
mod scene;

struct App {
    scene: Scene,
    redraw: bool,
    glfw: Glfw,
    window: PWindow,
}

fn my_glfw_error_handler(error: Error, description: String) {
    exit_on_error!(description);
}

impl App {
    fn init() -> Self {
        let Ok(mut glfw) = glfw::init(my_glfw_error_handler) else {
            exit_on_error!("failed to init glfw");
        };
        let Some((window, _)) =
            glfw.create_window(480, 360, "GLFW App", glfw::WindowMode::Windowed)
        else {
            exit_on_error!("failed to create window")
        };
        glfw.make_context_current(Some(&window));
        // getGlProcAddress();

        let mut app = Self {
            scene: Scene {},
            redraw: true,
            glfw,
            window,
        };
        window.set_framebuffer_size_callback(|w, width, height| {
            app.reshape(w, width, height);
        });
        window.set_refresh_callback(|w| {
            app.display(w);
        });
        window.set_key_callback(|w, key, scancode, action, mods| {
            app.keyboard(w, key, scancode, action, mods);
        });

        app
    }

    fn handle_event(&mut self, event: WindowEvent) {
        match event {
            _ => {}
        }
    }

    fn message_loop(&mut self) {
        while !self.window.should_close() {
            self.glfw.wait_events();
            if self.redraw {}
        }
    }

    fn reshape(&mut self, window: &mut Window, width: i32, height: i32) {
        self.scene.resize_my_world(width, height);
        self.redraw = true;
    }

    fn redraw(app: &mut App, window: &mut Window) {
        app.redraw = false;
        window.swap_buffers();
    }

    fn keyboard(
        &mut self,
        window: &mut Window,
        key: Key,
        scancode: Scancode,
        action: Action,
        mods: Modifiers,
    ) {
        if matches!(action, Action::Press | Action::Release) {
            match key {
                Key::Escape => {
                    window.set_should_close(true);
                }
                _ => {}
            }
        }
    }

    fn display(&mut self, window: &mut Window) {
        self.redraw = true;
    }

    fn cleanup(&mut self) {
        // app.scene.delete_my_world();
        // app.window.delete();
        // glfwTerminate();
    }
}

fn main() {
    App::init().message_loop();
}
