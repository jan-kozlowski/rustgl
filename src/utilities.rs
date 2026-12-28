use gl::{
    COMPILE_STATUS, INFO_LOG_LENGTH, INVALID_ENUM, INVALID_FRAMEBUFFER_OPERATION,
    INVALID_OPERATION, INVALID_VALUE, LINK_STATUS, MAJOR_VERSION, MINOR_VERSION, OUT_OF_MEMORY,
    SHADING_LANGUAGE_VERSION, STACK_OVERFLOW, STACK_UNDERFLOW, VERSION,
    types::{GLchar, GLenum, GLint, GLsizei, GLuint},
};
use glfw::Window;
use std::ffi::CStr;

#[macro_export]
macro_rules! function_name {
    () => {{
        fn f() {}
        fn type_name_of<T>(_: T) -> &'static str {
            std::any::type_name::<T>()
        }
        let name = type_name_of(f);
        name.strip_suffix("::f").unwrap_or(name)
    }};
}

#[macro_export]
macro_rules! exit_on_error {
    () => {
        panic!("Error: {}", $crate::function_name!())
    };
    ($($arg:tt)+) => {
        panic!("Error: {}", format_args!($($arg)+))
    };
}

#[macro_export]
macro_rules! exit_if_error {
    () => {
        let error = unsafe { gl::GetError() };
        if error != gl::NO_ERROR {
            panic!(
                "Error {} ({}): {}",
                error,
                $crate::utilities::get_gl_error_string(error),
                $crate::function_name!()
            );
        }
    };
}

pub fn get_gl_error_string(error: GLenum) -> &'static str {
    match error {
        INVALID_ENUM => "Invalid enum",
        INVALID_VALUE => "Invalid value",
        INVALID_OPERATION => "Invalid operation",
        STACK_OVERFLOW => "Stack overflow",
        STACK_UNDERFLOW => "Stack underflow",
        OUT_OF_MEMORY => "Out of memory",
        INVALID_FRAMEBUFFER_OPERATION => "Invalid framebuffer operation",
        _ => "Unknown error",
    }
}

fn gl_string(name: GLenum) -> String {
    unsafe {
        let ptr = gl::GetString(name);
        if ptr.is_null() {
            String::from("null")
        } else {
            CStr::from_ptr(ptr.cast()).to_string_lossy().into_owned()
        }
    }
}

pub fn print_gl_version() {
    println!(
        "OpenGL {}, GLSL {}",
        gl_string(VERSION),
        gl_string(SHADING_LANGUAGE_VERSION)
    );
}

fn compile_shader_strings(shader_type: GLenum, filenames: &[&str], src_lines: &[String]) -> GLuint {
    let lengths: Vec<GLint> = src_lines.iter().map(|s| s.len() as GLint).collect();
    let src_lines: Vec<*const GLchar> = src_lines.iter().map(|s| s.as_ptr().cast()).collect();

    let shader_id = unsafe { gl::CreateShader(shader_type) };
    if shader_id != 0 {
        let mut success = 0;
        unsafe {
            gl::ShaderSource(
                shader_id,
                src_lines.len() as GLsizei,
                src_lines.as_ptr(),
                lengths.as_ptr(),
            );
            gl::CompileShader(shader_id);
            gl::GetShaderiv(shader_id, COMPILE_STATUS, &mut success);
        }

        if success == 0 {
            eprintln!("shader: {}", filenames.join(", "));

            let mut logsize = 0;
            unsafe { gl::GetShaderiv(shader_id, INFO_LOG_LENGTH, &mut logsize) };
            if logsize > 1 {
                let mut log = vec![0u8; logsize as usize];
                unsafe {
                    gl::GetShaderInfoLog(shader_id, logsize, &mut logsize, log.as_mut_ptr().cast())
                };
                log.truncate(logsize as usize);
                eprintln!("{}", String::from_utf8_lossy(&log));
            }

            unsafe { gl::DeleteShader(shader_id) };
            return 0;
        }
    }

    exit_if_error!();
    shader_id
}

pub fn compile_shader_files(shader_type: GLenum, filenames: &[&str]) -> GLuint {
    let mut src_lines = Vec::new();

    for filename in filenames {
        match std::fs::read_to_string(filename) {
            Ok(src) => src_lines.push(src),
            Err(e) => {
                eprintln!("could not read {filename}: {e}");
                return 0;
            }
        }
    }

    compile_shader_strings(shader_type, filenames, &src_lines)
}

pub fn link_shader_program(shaders: &[GLuint], name: Option<&str>) -> GLuint {
    let program_id = unsafe { gl::CreateProgram() };
    if program_id != 0 {
        let mut success = 0;
        unsafe {
            for shader in shaders {
                gl::AttachShader(program_id, *shader);
            }
            gl::LinkProgram(program_id);
            gl::GetProgramiv(program_id, LINK_STATUS, &mut success);
        }

        if success == 0 {
            if let Some(name) = name {
                eprintln!("shader program: {name}");
            }

            let mut logsize = 0;
            unsafe { gl::GetProgramiv(program_id, INFO_LOG_LENGTH, &mut logsize) };
            if logsize > 1 {
                let mut log = vec![0u8; logsize as usize];
                unsafe {
                    gl::GetProgramInfoLog(
                        program_id,
                        logsize,
                        &mut logsize,
                        log.as_mut_ptr().cast(),
                    )
                };
                log.truncate(logsize as usize);
                eprintln!("{}", String::from_utf8_lossy(&log));
            }

            unsafe { gl::DeleteProgram(program_id) };
            return 0;
        }
    }

    exit_if_error!();
    program_id
}

pub fn get_gl_proc_addresses(window: &mut Window, major: GLint, minor: GLint) {
    gl::load_with(|s| {
        window
            .get_proc_address(s)
            .map_or(std::ptr::null(), |p| p as *const _)
    });
    let (mut ma, mut mi) = (0, 0);
    unsafe {
        (
            gl::GetIntegerv(MAJOR_VERSION, &mut ma),
            gl::GetIntegerv(MINOR_VERSION, &mut mi),
        )
    };

    if ma < major || (ma == major && mi < minor) {
        exit_on_error!(
            "requested OpenGL version {}.{} not supported, only {}.{} available",
            major,
            minor,
            ma,
            mi
        )
    }
}
