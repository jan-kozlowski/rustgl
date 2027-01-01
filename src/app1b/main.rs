use crate::scene::Scene;
use glfw::{
    Action, Context, Error, Glfw, GlfwReceiver, Key, Modifiers, MouseButton, PWindow, Scancode,
    WindowEvent,
};
use rustgl::{exit_on_error, utilities::get_gl_proc_addresses};

mod scene;

struct App {
    scene: Scene,
    redraw: bool,
    glfw: Glfw,
    window: PWindow,
    events: GlfwReceiver<(f64, WindowEvent)>,
    turning: bool,
    animate: bool,
    last_xi: f64,
    last_eta: f64,
}

fn my_glfw_error_handler(_error: Error, description: String) {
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
        get_gl_proc_addresses(&mut window, 4, 6);

        window.set_framebuffer_size_polling(true);
        window.set_refresh_polling(true);
        window.set_key_polling(true);
        window.set_char_polling(true);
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
            turning: false,
            animate: false,
            last_xi: 0.,
            last_eta: 0.,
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

            if self.animate {
                self.idle();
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
        self.scene.redraw_my_world();
        self.window.swap_buffers();
    }

    fn keyboard(&mut self, key: Key, _scancode: Scancode, action: Action, _mods: Modifiers) {
        if matches!(action, Action::Release) {
            if key == Key::Escape {
                self.window.set_should_close(true);
            }

            if key == Key::Space {
                self.toggle_animation()
            }
        }
    }

    fn display(&mut self) {
        self.redraw = true;
    }

    fn char(&mut self, charcode: char) {
        if self.process_char_command(charcode) {
            self.redraw = true;
        }
    }

    fn process_char_command(&mut self, charcode: char) -> bool {
        let oldopt = self.scene.opt;

        match charcode.to_ascii_uppercase() {
            'W' => self.scene.opt = scene::DrawOption::Vertex,
            'K' => self.scene.opt = scene::DrawOption::Edge,
            'S' => self.scene.opt = scene::DrawOption::Face,
            _ => {}
        }

        oldopt != self.scene.opt
    }

    fn mouse(&mut self, button: MouseButton, action: Action, _mods: Modifiers) {
        if !self.turning {
            if button == MouseButton::Left && action == Action::Press {
                (self.last_xi, self.last_eta) = self.window.get_cursor_pos();
                self.turning = true;
            }
        } else {
            if button == MouseButton::Left && action != Action::Press {
                self.turning = false;
            }
        }
    }

    fn motion(&mut self, x: f64, y: f64) {
        if self.turning && (x != self.last_xi || y != self.last_eta) {
            self.scene
                .rotate_viewer(x - self.last_xi, y - self.last_eta);
            self.last_xi = x;
            self.last_eta = y;
            self.redraw = true;
        }
    }

    fn cleanup(&mut self) {
        self.scene.delete_my_world();
    }

    fn toggle_animation(&mut self) {
        self.animate = !self.animate;
        if self.animate {
            self.scene.timer.tic();
        }
    }

    fn idle(&mut self) {
        if self.scene.move_on() {
            self.redraw = true;
        }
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
