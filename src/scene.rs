use crate::{
    math,
    utilities::{self, compile_shader_files, link_shader_program},
};
use gl::{
    FRAGMENT_SHADER, UNIFORM_BLOCK_DATA_SIZE, UNIFORM_BUFFER, VERTEX_SHADER,
    types::{GLint, GLuint},
};
use glfw::Key::PageUp;

pub struct Scene {
    program_id: GLuint,
    trbi: GLuint,
    trbuf: GLuint,
    trbsize: GLint,
    trbof: GLint,
}

impl Scene {
    pub fn init_my_world(width: i32, height: i32) -> Self {
        let mut scene = Self {
            program_id: 0,
            trbi: 0,
            trbuf: 0,
            trbsize: 0,
            trbof: 0,
        };

        scene.load_my_shaders();
        scene.init_model_matrix();
        scene.init_view_matrix();
        scene.construct_icosahedron_vao();
        scene.resize_my_world(width, height);

        scene
    }

    pub fn resize_my_world(&mut self, width: i32, height: i32) {}

    fn construct_icosahedron_vao(&mut self) {}

    fn init_view_matrix(&mut self) {}

    fn init_model_matrix(&mut self) {
        let m = math::M4::identity();
        // unsafe {
        //     gl::BindBuffer(UNIFORM_BUFFER, buffer);
        // }
    }

    fn load_my_shaders(&mut self) {
        let filenames = ["app1.vert.glsl", "app1.frag.glsl"];
        let utb_names = [
            "TransBlock",
            "TransBlock.model",
            "TransBlock.view",
            "TransBlock.projection",
        ];
        let shaders = [
            compile_shader_files(VERTEX_SHADER, &[filenames[0]]),
            compile_shader_files(FRAGMENT_SHADER, &[filenames[1]]),
        ];
        self.program_id = link_shader_program(&shaders, None);

        unsafe {
            self.trbi = gl::GetUniformBlockIndex(self.program_id, utb_names[0].as_ptr().cast());
            gl::GetActiveUniformBlockiv(
                self.program_id,
                self.trbi,
                UNIFORM_BLOCK_DATA_SIZE,
                &mut self.trbsize,
            );
        }
    }

    fn redraw_my_world(&self) {}

    pub fn delete_my_world(&mut self) {}
}
