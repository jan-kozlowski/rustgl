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
        let d = *rhs - *self;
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

vector! {
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    pub struct V4 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
        pub w: f32
    }
}

impl V3 {
    pub fn cross(&self, rhs: &Self) -> Self {
        Self {
            x: self.y * rhs.z - self.z * rhs.y,
            y: self.z * rhs.x - self.x * rhs.z,
            z: self.x * rhs.y - self.y * rhs.x,
        }
    }

    pub fn comp_rotation(
        (v2, angle_radians2): (Self, f64),
        (v1, angle_radians1): (Self, f64),
    ) -> (V3, f64) {
        let (v1, v2) = (v1.normalize(), v2.normalize());
        let (s1, c1) = sin_cos(angle_radians1 * 0.5);
        let (s2, c2) = sin_cos(angle_radians2 * 0.5);
        let (s1c2, s2c1, s2s1) = (s1 * c2, s2 * c1, s2 * s1);
        let v2v1 = v2.dot(&v1);
        let v2xv1 = v2.cross(&v1);
        let c = c2 * c1 - v2v1 * s2s1;
        let v = v2 * s2c1 + v1 * s1c2 + v2xv1 * s2s1;
        let s = v.length();
        if s > 0. {
            (v * (1. / s), 2. * s.atan2(c) as f64)
        } else {
            (V3::new(1., 0., 0.), 0.)
        }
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

    pub fn inv_translate(v: V3) -> Self {
        Self::translate(v * -1.)
    }

    pub fn inv_translate_m(&mut self, v: V3) {
        *self = Self::inv_translate(v) * *self;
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

    pub fn rotate(v: V3, angle_radians: f64) -> Self {
        let v = v.normalize();
        let (s, c) = sin_cos(angle_radians);
        let c1 = 1. - c;
        let (x, y, z) = (v.x, v.y, v.z);
        Self {
            data: [
                [x * x * c1 + c, x * y * c1 - z * s, x * z * c1 + y * s, 0.],
                [x * y * c1 + z * s, y * y * c1 + c, y * z * c1 - x * s, 0.],
                [x * z * c1 - y * s, y * z * c1 + x * s, z * z * c1 + c, 0.],
                [0., 0., 0., 1.],
            ],
        }
    }

    pub fn rotate_x(angle_radians: f64) -> Self {
        let (s, c) = sin_cos(angle_radians);
        Self {
            data: [
                [1., 0., 0., 0.],
                [0., c, -s, 0.],
                [0., s, c, 0.],
                [0., 0., 0., 1.],
            ],
        }
    }

    pub fn rotate_y(angle_radians: f64) -> Self {
        let (s, c) = sin_cos(angle_radians);
        Self {
            data: [
                [c, 0., s, 0.],
                [0., 1., 0., 0.],
                [-s, 0., c, 0.],
                [0., 0., 0., 1.],
            ],
        }
    }

    pub fn rotate_z(angle_radians: f64) -> Self {
        let (s, c) = sin_cos(angle_radians);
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
        let mut m = *self;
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

fn sin_cos(angle_radians: f64) -> (f32, f32) {
    (angle_radians.sin() as f32, angle_radians.cos() as f32)
}
