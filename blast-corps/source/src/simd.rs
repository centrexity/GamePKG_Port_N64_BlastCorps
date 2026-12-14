//! SIMD helpers.
//!
//! In a real package these call the GamePKG host SIMD helpers
//! (`simd_f32x4_*`, `simd_f32x8_*`, `simd_u32x4_*`, `simd_u32x8_*`
//! in `engines/native-services/client.rs`). The dev shim below is a
//! scalar, exactly-correct implementation of the same operations so
//! the dev binary and the tests exercise the same semantics.
//! No architecture intrinsics, no `core::arch`, no `core::simd`:
//! guest code may use only the GamePKG SIMD helpers.

/// Element-wise f32x4 add.
pub fn f32x4_add(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

/// Element-wise f32x4 multiply.
pub fn f32x4_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

/// Fused multiply-add: a * b + c, element-wise.
pub fn f32x4_mul_add(a: [f32; 4], b: [f32; 4], c: [f32; 4]) -> [f32; 4] {
    [
        a[0] * b[0] + c[0],
        a[1] * b[1] + c[1],
        a[2] * b[2] + c[2],
        a[3] * b[3] + c[3],
    ]
}

/// Dot product of two f32x4 vectors.
pub fn f32x4_dot(a: [f32; 4], b: [f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}

/// Horizontal sum of an f32x4.
pub fn f32x4_sum(v: [f32; 4]) -> f32 {
    v[0] + v[1] + v[2] + v[3]
}

/// Element-wise u32x4 wrapping add.
pub fn u32x4_add(a: [u32; 4], b: [u32; 4]) -> [u32; 4] {
    [
        a[0].wrapping_add(b[0]),
        a[1].wrapping_add(b[1]),
        a[2].wrapping_add(b[2]),
        a[3].wrapping_add(b[3]),
    ]
}

/// Horizontal wrapping sum of a u32x4.
pub fn u32x4_wrapping_sum(v: [u32; 4]) -> u32 {
    v[0]
        .wrapping_add(v[1])
        .wrapping_add(v[2])
        .wrapping_add(v[3])
}

/// 4x4 matrix-times-vector, the `gu` workhorse (lookat /
/// perspective / mtxcat in the decomp's `gu/`). Written as four
/// dot products so the package build can map each to the host
/// `simd_f32x4_dot` helper.
pub fn mat4_mul_vec4(m: [[f32; 4]; 4], v: [f32; 4]) -> [f32; 4] {
    [
        f32x4_dot(m[0], v),
        f32x4_dot(m[1], v),
        f32x4_dot(m[2], v),
        f32x4_dot(m[3], v),
    ]
}

