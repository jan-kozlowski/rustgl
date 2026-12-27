use gl::{
    INVALID_ENUM, INVALID_FRAMEBUFFER_OPERATION, INVALID_OPERATION, INVALID_VALUE, NO_ERROR,
    OUT_OF_MEMORY, SHADING_LANGUAGE_VERSION, STACK_OVERFLOW, STACK_UNDERFLOW, VERSION,
    types::GLenum,
};
use std::ffi::CStr;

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

macro_rules! exit_on_error {
    () => {
        panic!("Error: {}", function_name!());
    };
}

macro_rules! exit_if_error {
    () => {
        let error = unsafe { gl::GetError() };
        if error != NO_ERROR {
            panic!(
                "Error {} ({}): {}",
                error,
                get_gl_error_string(error),
                function_name!()
            );
        }
    };
}

fn get_gl_error_string(error: GLenum) -> &'static str {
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
