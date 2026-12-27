use crate::math;
use gl::UNIFORM_BUFFER;

pub struct Scene;

impl Scene {
    pub fn init_my_world(&mut self, width: i32, height: i32) {
        // load_my_shaders();
        // init_model_matrix();
        // init_view_matrix();
        // construct_icosahedron_vao();
        // resize_my_world(width, height);
    }

    pub fn resize_my_world(&mut self, width: i32, height: i32) {
        todo!()
    }

    fn construct_icosahedron_vao(&mut self) {
        todo!()
    }

    fn init_view_matrix(&mut self) {
        todo!()
    }

    fn init_model_matrix(&mut self) {
        let m = math::M4::identity();
        // unsafe {
        //     gl::BindBuffer(UNIFORM_BUFFER, buffer);
        // }
    }

    fn load_my_shaders() {
        todo!()
    }

    fn redraw_my_world(&self) {}
}
