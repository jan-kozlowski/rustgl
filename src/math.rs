use std::ops::{Add, AddAssign, Mul, MulAssign, Sub, SubAssign};

#[macro_export]
macro_rules! vector {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident {
            $($fvis:vis $f:ident : f32), +$(,)?
        }
    ) => {
        $(#[$meta])*
        $vis struct $name {
            $($fvis $f: f32),+
        }

        impl Vector for $name {
            fn dot(&self, rhs: &Self) -> f32 {
                0. $(+ self.$f * rhs.$f)+
            }
        }

        impl $name {
            pub fn new($($f: f32),+) -> Self {
                Self { $($f),+ }
            }
        }

        impl MulAssign<f32> for $name {
            fn mul_assign(&mut self, rhs: f32) {
                $(self.$f *= rhs;)+
            }
        }

        impl Mul<f32> for $name {
            type Output = Self;

            fn mul(mut self, rhs: f32) -> Self::Output {
                self *= rhs;
                self
            }
        }

        impl AddAssign for $name {
            fn add_assign(&mut self, rhs: Self) {
                $(self.$f += rhs.$f;)+
            }
        }

        impl Add for $name {
            type Output = Self;

            fn add(mut self, rhs: Self) -> Self::Output {
                self += rhs;
                self
            }
        }

        impl SubAssign for $name {
            fn sub_assign(&mut self, rhs: Self) {
                $(self.$f -= rhs.$f;)+
            }
        }

        impl Sub for $name {
            type Output = Self;

            fn sub(mut self, rhs: Self) -> Self::Output {
                self -= rhs;
                self
            }
        }
    };
}

pub trait Vector: Copy + Mul<f32, Output = Self> + Sub<Output = Self> {
    fn dot(&self, rhs: &Self) -> f32;

    fn length(&self) -> f32 {
        self.dot(self).sqrt()
    }

    fn normalize(self) -> Self {
        let length = self.length();
        if length > 0. {
            self * (1. / length)
        } else {
            self
        }
    }

    fn direction(&self, rhs: &Self) -> Self {
        let d = *self - *rhs;
        d.normalize()
    }
}

vector! {
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    pub struct V2 {
        pub x: f32,
        pub y: f32,
    }
}

vector! {
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    pub struct V3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
}

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct M4 {
    data: [[f32; 4]; 4],
}

impl M4 {
    pub fn as_ptr(&self) -> *const [f32; 4] {
        self.data.as_ptr()
    }

    pub fn identity() -> Self {
        Self {
            data: [
                [1., 0., 0., 0.],
                [0., 1., 0., 0.],
                [0., 0., 1., 0.],
                [0., 0., 0., 1.],
            ],
        }
    }

    pub fn frustum(
        left: f32,
        right: f32,
        bottom: f32,
        top: f32,
        near: f32,
        far: f32,
    ) -> (Self, Self) {
        let rl = right - left;
        let tb = top - bottom;
        let nf = near - far;
        let n2 = near + near;

        let m = Self {
            data: [
                [n2 / rl, 0., (right + left) / rl, 0.],
                [0., n2 / tb, (top + bottom) / tb, 0.],
                [0., 0., (near + far) / nf, n2 * far / nf],
                [0., 0., -1., 0.],
            ],
        };

        let m_inv = Self {
            data: [
                [rl / n2, 0., 0., (right + left) / n2],
                [0., tb / n2, 0., (top + bottom) / n2],
                [0., 0., 0., -1.],
                [0., 0., nf / (n2 * far), (near + far) / (n2 * far)],
            ],
        };

        (m, m_inv)
    }

    pub fn translate(v: V3) -> Self {
        Self {
            data: [
                [1., 0., 0., v.x],
                [0., 1., 0., v.y],
                [0., 0., 1., v.z],
                [0., 0., 0., 1.],
            ],
        }
    }

    pub fn scale(v: V3) -> Self {
        Self {
            data: [
                [v.x, 0., 0., 0.],
                [0., v.y, 0., 0.],
                [0., 0., v.z, 0.],
                [0., 0., 0., 1.],
            ],
        }
    }

    pub fn rotate_x(angle_radians: f32) -> Self {
        let s = angle_radians.sin();
        let c = angle_radians.cos();
        Self {
            data: [
                [1., 0., 0., 0.],
                [0., c, -s, 0.],
                [0., s, c, 0.],
                [0., 0., 0., 1.],
            ],
        }
    }

    pub fn rotate_y(angle_radians: f32) -> Self {
        let s = angle_radians.sin();
        let c = angle_radians.cos();
        Self {
            data: [
                [c, 0., s, 0.],
                [0., 1., 0., 0.],
                [-s, 0., c, 0.],
                [0., 0., 0., 1.],
            ],
        }
    }

    pub fn rotate_z(angle_radians: f32) -> Self {
        let s = angle_radians.sin();
        let c = angle_radians.cos();
        Self {
            data: [
                [c, -s, 0., 0.],
                [s, c, 0., 0.],
                [0., 0., 1., 0.],
                [0., 0., 0., 1.],
            ],
        }
    }

    pub fn transpose(&self) -> Self {
        let mut m = self.clone();
        for row in 0..4 {
            for col in 0..4 {
                m.data[row][col] = self.data[col][row];
            }
        }
        m
    }
}

impl MulAssign for M4 {
    fn mul_assign(&mut self, rhs: Self) {
        self.data = std::array::from_fn(|row| {
            std::array::from_fn(|col| (0..4).map(|k| self.data[row][k] * rhs.data[k][col]).sum())
        });
    }
}

impl Mul for M4 {
    type Output = Self;

    fn mul(mut self, rhs: Self) -> Self::Output {
        self *= rhs;
        self
    }
}
