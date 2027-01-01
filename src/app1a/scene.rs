use std::f64;

use gl::{
    ARRAY_BUFFER, COLOR_BUFFER_BIT, DEPTH_BUFFER_BIT, DEPTH_TEST, DYNAMIC_DRAW,
    ELEMENT_ARRAY_BUFFER, FALSE, FLOAT, FRAGMENT_SHADER, LINE_STRIP, LINES, POINTS, STATIC_DRAW,
    TRIANGLE_FAN, TRIANGLE_STRIP, TRUE, UNIFORM_BLOCK_DATA_SIZE, UNIFORM_BUFFER, UNIFORM_OFFSET,
    UNSIGNED_BYTE, VERTEX_SHADER,
    types::{GLchar, GLfloat, GLint, GLsizei, GLsizeiptr, GLubyte, GLuint},
};
use rustgl::{
    exit_if_error,
    math::{M4, V3, V4, Vector},
    timer::Timer,
    utilities::{compile_shader_files, link_shader_program},
};

#[derive(Default, PartialEq, Clone, Copy)]
pub enum DrawOption {
    Vertex,
    Edge,
    #[default]
    Face,
}

#[derive(Default)]
pub struct Scene {
    program_id: GLuint,
    trbi: GLuint,
    trbuf: GLuint,
    trbsize: GLint,
    trbofs: [GLint; 3],
    icos_vao: GLuint,
    icos_vbo: [GLuint; 3],
    pub opt: DrawOption,
    win_width: i32,
    win_height: i32,
    left: f32,
    right: f32,
    bottom: f32,
    top: f32,
    near: f32,
    far: f32,
    viewer_rvec: V3,
    viewer_rangle: f64,
    viewer_pos: V4,
    model_rot_axis: V3,
    model_rot_angle: f64,
    pub timer: Timer,
}

impl Scene {
    pub fn init_my_world(width: i32, height: i32) -> Self {
        let mut scene = Self {
            viewer_rvec: V3::new(1., 0., 0.),
            viewer_rangle: 0.,
            viewer_pos: V4::new(0., 0., 10., 1.),
            model_rot_axis: V3::new(0., 1., 0.),
            model_rot_angle: 0.,
            timer: Timer::init(),
            ..Default::default()
        };

        scene.load_my_shaders();
        scene.setup_model_matrix(scene.model_rot_axis, scene.model_rot_angle);
        scene.init_view_matrix();
        scene.construct_icosahedron_vao();
        scene.resize_my_world(width, height);

        scene
    }

    pub fn resize_my_world(&mut self, width: i32, height: i32) {
        let alpha = (0.1_f32).asin();
        let near = 5.;
        let far = 15.;
        let top = near * alpha.tan();
        let lr = top * width as f32 / height as f32;

        self.win_width = width;
        self.win_height = height;
        self.left = -lr;
        self.right = lr;
        self.bottom = -top;
        self.top = top;
        self.near = near;
        self.far = far;

        let (m, _) = M4::frustum(
            self.left,
            self.right,
            self.bottom,
            self.top,
            self.near,
            self.far,
        );

        unsafe {
            gl::Viewport(0, 0, self.win_width, self.win_height);
            gl::BindBuffer(UNIFORM_BUFFER, self.trbuf);
            gl::BufferSubData(
                UNIFORM_BUFFER,
                self.trbofs[2] as GLsizeiptr,
                size_of_val(&m) as GLsizeiptr,
                m.as_ptr().cast(),
            );
        }
        exit_if_error!();
    }

    fn construct_icosahedron_vao(&mut self) {
        let a = ((5. - 5_f32.sqrt()) / 10.).sqrt();
        let b = ((5. + 5_f32.sqrt()) / 10.).sqrt();

        let vertpos: [[GLfloat; 3]; 12] = [
            [-a, 0.0, -b],
            [a, 0.0, -b],
            [0.0, -b, -a],
            [-b, -a, 0.0],
            [-b, a, 0.0],
            [0.0, b, -a],
            [a, 0.0, b],
            [-a, 0.0, b],
            [0.0, -b, a],
            [b, -a, 0.0],
            [b, a, 0.0],
            [0.0, b, a],
        ];
        let vertcol: [[GLubyte; 3]; 12] = [
            [255, 0, 0],
            [255, 127, 0],
            [255, 255, 0],
            [127, 255, 0],
            [0, 255, 0],
            [0, 255, 127],
            [0, 255, 255],
            [0, 127, 255],
            [0, 0, 255],
            [127, 0, 255],
            [255, 0, 255],
            [255, 0, 127],
        ];
        let vertind: [GLubyte; 62] = [
            0, 1, 2, 0, 3, 4, 0, 5, 1, 9, 2, 8, 3, 7, 4, 11, 5, 10, 9, 6, 8, 7, 6, 11, 7, 1, 10, 6,
            2, 3, 4, 5, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 1, 6, 7, 8, 9, 10, 11, 7, 1, 9, 2, 8, 3, 7,
            4, 11, 5, 10, 1, 9,
        ];

        unsafe {
            gl::GenVertexArrays(1, &mut self.icos_vao);
            gl::BindVertexArray(self.icos_vao);
            gl::GenBuffers(self.icos_vbo.len() as GLsizei, self.icos_vbo.as_mut_ptr());

            gl::BindBuffer(ARRAY_BUFFER, self.icos_vbo[0]);
            gl::BufferData(
                ARRAY_BUFFER,
                size_of_val(&vertpos) as GLsizeiptr,
                vertpos.as_ptr().cast(),
                STATIC_DRAW,
            );
            gl::EnableVertexAttribArray(0);
            gl::VertexAttribPointer(
                0,
                3,
                FLOAT,
                FALSE,
                3 * size_of::<GLfloat>() as GLsizei,
                std::ptr::null(),
            );

            gl::BindBuffer(ARRAY_BUFFER, self.icos_vbo[1]);
            gl::BufferData(
                ARRAY_BUFFER,
                size_of_val(&vertcol) as GLsizeiptr,
                vertcol.as_ptr().cast(),
                STATIC_DRAW,
            );
            gl::EnableVertexAttribArray(1);
            gl::VertexAttribPointer(
                1,
                3,
                UNSIGNED_BYTE,
                TRUE,
                3 * size_of::<GLubyte>() as GLsizei,
                std::ptr::null(),
            );

            gl::BindBuffer(ELEMENT_ARRAY_BUFFER, self.icos_vbo[2]);
            gl::BufferData(
                ELEMENT_ARRAY_BUFFER,
                size_of_val(&vertind) as GLsizeiptr,
                vertind.as_ptr().cast(),
                STATIC_DRAW,
            );

            gl::BindVertexArray(0);
        }
        exit_if_error!();
    }

    fn setup_model_matrix(&mut self, axis: V3, angle_radians: f64) {
        let m = M4::rotate(axis, angle_radians);
        unsafe {
            gl::BindBuffer(UNIFORM_BUFFER, self.trbuf);
            gl::BufferSubData(
                UNIFORM_BUFFER,
                self.trbofs[0] as isize,
                size_of_val(&m) as isize,
                m.as_ptr().cast(),
            );
        }
        exit_if_error!();
    }

    fn init_view_matrix(&mut self) {
        let v = V3::new(-self.viewer_pos.x, -self.viewer_pos.y, -self.viewer_pos.z);
        let m = M4::translate(v);

        unsafe {
            gl::BindBuffer(UNIFORM_BUFFER, self.trbuf);
            gl::BufferSubData(
                UNIFORM_BUFFER,
                self.trbofs[1] as isize,
                size_of_val(&m) as isize,
                m.as_ptr().cast(),
            );
        }
        exit_if_error!();
    }

    pub fn rotate_viewer(&mut self, delta_xi: f64, delta_eta: f64) {
        if delta_xi == 0. && delta_eta == 0. {
            return;
        }

        let vi = V3::new(
            delta_eta as f32 * (self.right - self.left) / (self.win_height as f32),
            delta_xi as f32 * (self.top - self.bottom) / (self.win_width as f32),
            0.,
        )
        .normalize();
        let angle_radians_i = -3_f64.to_radians();
        let (vk, angle_radians_k) = V3::comp_rotation(
            (self.viewer_rvec, self.viewer_rangle),
            (vi, angle_radians_i),
        );
        self.viewer_rvec = vk;
        self.viewer_rangle = angle_radians_k;
        let mut vm = M4::rotate(self.viewer_rvec, -self.viewer_rangle);
        vm.inv_translate_m(V3::new(
            self.viewer_pos.x,
            self.viewer_pos.y,
            self.viewer_pos.z,
        ));
        unsafe {
            gl::BindBuffer(UNIFORM_BUFFER, self.trbuf);
            gl::BufferSubData(
                UNIFORM_BUFFER,
                self.trbofs[1] as GLsizeiptr,
                size_of_val(&vm) as GLsizeiptr,
                vm.as_ptr().cast(),
            );
        }
        exit_if_error!();
    }

    fn load_my_shaders(&mut self) {
        let filenames = [
            concat!(env!("CARGO_MANIFEST_DIR"), "/src/app1/app1.vert.glsl"),
            concat!(env!("CARGO_MANIFEST_DIR"), "/src/app1/app1.frag.glsl"),
        ];
        let utb_names: [*const GLchar; 4] = [
            c"TransBlock".as_ptr(),
            c"TransBlock.model".as_ptr(),
            c"TransBlock.view".as_ptr(),
            c"TransBlock.projection".as_ptr(),
        ];
        let shaders = [
            compile_shader_files(VERTEX_SHADER, &[filenames[0]]),
            compile_shader_files(FRAGMENT_SHADER, &[filenames[1]]),
        ];
        self.program_id = link_shader_program(&shaders, None);

        unsafe {
            self.trbi = gl::GetUniformBlockIndex(self.program_id, utb_names[0]);
            gl::GetActiveUniformBlockiv(
                self.program_id,
                self.trbi,
                UNIFORM_BLOCK_DATA_SIZE,
                &mut self.trbsize,
            );
            let mut indices = [0 as GLuint; 3];
            gl::GetUniformIndices(
                self.program_id,
                indices.len() as GLsizei,
                utb_names[1..].as_ptr(),
                indices.as_mut_ptr(),
            );
            gl::GetActiveUniformsiv(
                self.program_id,
                indices.len() as GLsizei,
                indices.as_ptr(),
                UNIFORM_OFFSET,
                self.trbofs.as_mut_ptr(),
            );
            gl::UniformBlockBinding(self.program_id, self.trbi, 0);
            gl::GenBuffers(1, &mut self.trbuf);
            gl::BindBufferBase(UNIFORM_BUFFER, 0, self.trbuf);
            gl::BufferData(
                UNIFORM_BUFFER,
                self.trbsize as isize,
                std::ptr::null(),
                DYNAMIC_DRAW,
            );
            for shader in shaders {
                gl::DeleteShader(shader);
            }
        }
        exit_if_error!();
    }

    pub fn redraw_my_world(&self) {
        unsafe {
            gl::ClearColor(1., 1., 1., 1.);
            gl::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT);
            gl::Enable(DEPTH_TEST);
            self.draw_icosahedron();
            gl::Flush();
        }
    }

    pub fn delete_my_world(&mut self) {
        unsafe {
            gl::UseProgram(0);
            gl::DeleteProgram(self.program_id);
            gl::DeleteBuffers(1, &self.trbuf);
            gl::DeleteVertexArrays(1, &self.icos_vao);
            gl::DeleteBuffers(self.icos_vbo.len() as GLsizei, self.icos_vbo.as_ptr());
        }
        exit_if_error!();
    }

    fn draw_icosahedron(&self) {
        unsafe {
            gl::UseProgram(self.program_id);
            gl::BindVertexArray(self.icos_vao);

            match self.opt {
                DrawOption::Vertex => {
                    gl::PointSize(5.);
                    gl::DrawArrays(POINTS, 0, 12);
                }
                DrawOption::Edge => {
                    gl::DrawElements(LINE_STRIP, 25, UNSIGNED_BYTE, std::ptr::null());
                    gl::DrawElements(
                        LINE_STRIP,
                        3,
                        UNSIGNED_BYTE,
                        (25 * size_of::<GLubyte>()) as *const _,
                    );
                    gl::DrawElements(
                        LINES,
                        8,
                        UNSIGNED_BYTE,
                        (28 * size_of::<GLubyte>()) as *const _,
                    );
                }
                DrawOption::Face => {
                    gl::DrawElements(
                        TRIANGLE_FAN,
                        7,
                        UNSIGNED_BYTE,
                        (36 * size_of::<GLubyte>()) as *const _,
                    );
                    gl::DrawElements(
                        TRIANGLE_FAN,
                        7,
                        UNSIGNED_BYTE,
                        (43 * size_of::<GLubyte>()) as *const _,
                    );
                    gl::DrawElements(
                        TRIANGLE_STRIP,
                        12,
                        UNSIGNED_BYTE,
                        (50 * size_of::<GLubyte>()) as *const _,
                    );
                }
            }

            gl::BindVertexArray(0);
        }

        exit_if_error!();
    }

    pub fn move_on(&mut self) -> bool {
        const ANGULAR_VELOCITY: f64 = f64::consts::FRAC_PI_4;
        self.model_rot_angle += ANGULAR_VELOCITY * self.timer.toc_tic();
        if self.model_rot_angle >= f64::consts::PI {
            self.model_rot_angle -= 2. * f64::consts::PI;
        }
        self.setup_model_matrix(self.model_rot_axis, self.model_rot_angle);
        return true;
    }
}
