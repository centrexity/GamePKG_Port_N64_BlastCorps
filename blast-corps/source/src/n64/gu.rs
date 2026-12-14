//! libultra `gu` matrix helpers, ported from the decomp's
//! `game/src/hd_code/gu/` (`perspective.c`, `lookat.c`,
//! `mtxutil.c`, `rotate.c`, `scale.c`, `translate.c`).
//! These are the exact functions the game calls to build its
//! per-frame projection/modelview matrices (`hd.c` ~2477):
//! `guPerspective(&projection, &perspNorm, g_levelFOV,
//! ASPECT_RATIO, 10.0f, 20000.0f, 1.0f)` (far 10000 in two
//! other paths), `guLookAt` for the chase camera, `guMtxF2L`
//! to upload the matrix into the display list. Matrices here
//! are row-major `[4][4] f32`, matching the C `float mf[4][4]`
//! layout; `Mtx` is the 64-byte RSP fixed-point form
//! (Q16.16, integer parts packed in the first 8 words, fraction
//! parts in the next 8 — see `guMtxF2L` in `mtxutil.c`).

/// `ASPECT_RATIO` 1.33333333 (`hd.c`).
pub const ASPECT_RATIO: f32 = 4.0 / 3.0;
/// Normal in-game field of view (`g_levelFOV`, `hd.c`).
pub const LEVEL_FOV: f32 = 45.0;
/// The wide FOV used in one path (`1D990.c:1077/1082`).
pub const LEVEL_FOV_WIDE: f32 = 80.0;
/// Projection near/far planes (`hd.c` `guPerspective` calls).
pub const PROJ_NEAR: f32 = 10.0;
pub const PROJ_FAR: f32 = 20000.0;
pub const PROJ_FAR_ALT: f32 = 10000.0;

pub fn identity() -> [[f32; 4]; 4] {
    let mut m: [[f32; 4]; 4] = [[0.0; 4]; 4];
    let mut i = 0usize;
    while i < 4 {
        m[i][i] = 1.0;
        i += 1;
    }
    m
}

/// `guMtxIdent` — set a matrix to identity.
pub fn mtx_ident(m: &mut [[f32; 4]; 4]) {
    *m = identity();
}

/// `guMtxCat` (`mtxutil.c`): `m = m1 * m2` (row-major).
pub fn mtx_cat(a: &[[f32; 4]; 4], b: &[[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out: [[f32; 4]; 4] = [[0.0; 4]; 4];
    let mut i = 0usize;
    while i < 4 {
        let mut j = 0usize;
        while j < 4 {
            let mut sum = 0.0f32;
            let mut k = 0usize;
            while k < 4 {
                sum += a[i][k] * b[k][j];
                k += 1;
            }
            out[i][j] = sum;
            j += 1;
        }
        i += 1;
    }
    out
}

/// `guPerspectiveF` (`gu/perspective.c`): fovy in degrees.
/// mf[0][0] = cot/aspect; mf[1][1] = cot; mf[2][2] =
/// (near+far)/(near-far); mf[2][3] = -1; mf[3][2] =
/// 2*near*far/(near-far); mf[3][3] = 0; all entries scaled.
/// `persp_norm` = (2*65536)/(near+far), or 0xFFFF when
/// near+far <= 2 (`perspective.c`).
pub fn perspective_f(fovy_deg: f32, aspect: f32, near: f32, far: f32, scale: f32) -> ([[f32; 4]; 4], u16) {
    let mut m: [[f32; 4]; 4] = [[0.0; 4]; 4];
    let fovy_rad = fovy_deg * core::f32::consts::PI / 180.0;
    let half = fovy_rad * 0.5;
    let cot = half.cos() / half.sin();
    m[0][0] = cot / aspect;
    m[1][1] = cot;
    m[2][2] = (near + far) / (near - far);
    m[2][3] = -1.0;
    m[3][2] = 2.0 * near * far / (near - far);
    let mut i = 0usize;
    while i < 4 {
        let mut j = 0usize;
        while j < 4 {
            m[i][j] *= scale;
            j += 1;
        }
        i += 1;
    }
    let persp_norm: u16 = if near + far <= 2.0 {
        0xFFFF
    } else {
        (131072.0 / (near + far)) as u16
    };
    (m, persp_norm)
}

/// `guPerspective` — `guPerspectiveF` with scale 1.0.
pub fn perspective(fovy_deg: f32, aspect: f32, near: f32, far: f32) -> ([[f32; 4]; 4], u16) {
    perspective_f(fovy_deg, aspect, near, far, 1.0)
}

/// `guLookAtF` (`gu/lookat.c`): look = at-eye, negated and
/// normalized; right = up x look, normalized; up = look x
/// right, normalized; columns are right/up/-look, row 3 holds
/// the eye dot products (negated).
pub fn look_at_f(eye: [f32; 3], at: [f32; 3], up: [f32; 3]) -> [[f32; 4]; 4] {
    let mut look: [f32; 3] = [at[0] - eye[0], at[1] - eye[1], at[2] - eye[2]];
    let mut len = (look[0] * look[0] + look[1] * look[1] + look[2] * look[2]).sqrt();
    if len == 0.0 {
        len = 1.0;
    }
    look[0] /= len;
    look[1] /= len;
    look[2] /= len;
    let mut right: [f32; 3] = [
        up[1] * look[2] - up[2] * look[1],
        up[2] * look[0] - up[0] * look[2],
        up[0] * look[1] - up[1] * look[0],
    ];
    let mut rlen = (right[0] * right[0] + right[1] * right[1] + right[2] * right[2]).sqrt();
    if rlen == 0.0 {
        rlen = 1.0;
    }
    right[0] /= rlen;
    right[1] /= rlen;
    right[2] /= rlen;
    let up2: [f32; 3] = [
        look[1] * right[2] - look[2] * right[1],
        look[2] * right[0] - look[0] * right[2],
        look[0] * right[1] - look[1] * right[0],
    ];
    let mut m: [[f32; 4]; 4] = [[0.0; 4]; 4];
    m[0][0] = right[0];
    m[1][0] = right[1];
    m[2][0] = right[2];
    m[3][0] = -(eye[0] * right[0] + eye[1] * right[1] + eye[2] * right[2]);
    m[0][1] = up2[0];
    m[1][1] = up2[1];
    m[2][1] = up2[2];
    m[3][1] = -(eye[0] * up2[0] + eye[1] * up2[1] + eye[2] * up2[2]);
    m[0][2] = -look[0];
    m[1][2] = -look[1];
    m[2][2] = -look[2];
    m[3][2] = eye[0] * look[0] + eye[1] * look[1] + eye[2] * look[2];
    m[3][3] = 1.0;
    m
}

/// `guLookAt` — `guLookAtF` with up = (0,1,0).
pub fn look_at(eye: [f32; 3], at: [f32; 3]) -> [[f32; 4]; 4] {
    look_at_f(eye, at, [0.0, 1.0, 0.0])
}

/// `guTranslateF` (`gu/translate.c`): translation matrix.
pub fn translate_f(x: f32, y: f32, z: f32) -> [[f32; 4]; 4] {
    let mut m = identity();
    m[3][0] = x;
    m[3][1] = y;
    m[3][2] = z;
    m
}

/// `guScaleF` (`gu/scale.c`): scale matrix.
pub fn scale_f(x: f32, y: f32, z: f32) -> [[f32; 4]; 4] {
    let mut m: [[f32; 4]; 4] = [[0.0; 4]; 4];
    m[0][0] = x;
    m[1][1] = y;
    m[2][2] = z;
    m[3][3] = 1.0;
    m
}

/// `guRotateF` (`gu/rotate.c`): rotation about an axis, angle
/// in degrees. The C uses `guNormalize` on the axis and the
/// standard Rodrigues form.
pub fn rotate_f(angle_deg: f32, axis: [f32; 3]) -> [[f32; 4]; 4] {
    let mut ax = axis;
    let len = (ax[0] * ax[0] + ax[1] * ax[1] + ax[2] * ax[2]).sqrt();
    if len != 0.0 {
        ax[0] /= len;
        ax[1] /= len;
        ax[2] /= len;
    }
    let angle = angle_deg * core::f32::consts::PI / 180.0;
    let c = angle.cos();
    let s = angle.sin();
    let t = 1.0 - c;
    let (x, y, z) = (ax[0], ax[1], ax[2]);
    let mut m: [[f32; 4]; 4] = [[0.0; 4]; 4];
    m[0][0] = t * x * x + c;
    m[0][1] = t * x * y + s * z;
    m[0][2] = t * x * z - s * y;
    m[1][0] = t * x * y - s * z;
    m[1][1] = t * y * y + c;
    m[1][2] = t * y * z + s * x;
    m[2][0] = t * x * z + s * y;
    m[2][1] = t * y * z - s * x;
    m[2][2] = t * z * z + c;
    m[3][3] = 1.0;
    m
}

/// `guMtxF2L` (`gu/mtxutil.c`): float matrix -> 64-byte RSP
/// `Mtx` (Q16.16 fixed point; integer parts in words 0-7,
/// fraction parts in words 8-15, interleaved per row pair).
pub fn mtx_f2l(mf: &[[f32; 4]; 4]) -> [u8; 64] {
    let mut out: [u8; 64] = [0; 64];
    let mut i = 0usize;
    while i < 4 {
        let mut j = 0usize;
        while j < 2 {
            let e1: i32 = (mf[i][j * 2] * 65536.0) as i32;
            let e2: i32 = (mf[i][j * 2 + 1] * 65536.0) as i32;
            let ai: u32 = ((e1 as u32) & 0xFFFF0000) | (((e2 as u32) >> 16) & 0xFFFF);
            let af: u32 = (((e1 as u32) << 16) & 0xFFFF0000) | ((e2 as u32) & 0xFFFF);
            let ai_off = (i * 2 + j) * 4;
            let af_off = 32 + (i * 2 + j) * 4;
            out[ai_off..ai_off + 4].copy_from_slice(&ai.to_be_bytes());
            out[af_off..af_off + 4].copy_from_slice(&af.to_be_bytes());
            j += 1;
        }
        i += 1;
    }
    out
}

/// `guMtxL2F` (`gu/mtxutil.c`): 64-byte RSP `Mtx` -> float
/// matrix. Inverse of `mtx_f2l`.
pub fn mtx_l2f(m: &[u8; 64]) -> [[f32; 4]; 4] {
    let mut mf: [[f32; 4]; 4] = [[0.0; 4]; 4];
    let mut i = 0usize;
    while i < 4 {
        let mut j = 0usize;
        while j < 2 {
            let ai = u32::from_be_bytes([m[(i * 2 + j) * 4], m[(i * 2 + j) * 4 + 1], m[(i * 2 + j) * 4 + 2], m[(i * 2 + j) * 4 + 3]]);
            let af = u32::from_be_bytes([m[32 + (i * 2 + j) * 4], m[32 + (i * 2 + j) * 4 + 1], m[32 + (i * 2 + j) * 4 + 2], m[32 + (i * 2 + j) * 4 + 3]]);
            let e1: i32 = ((ai & 0xFFFF0000) | ((af >> 16) & 0xFFFF)) as i32;
            let e2: i32 = (((ai << 16) & 0xFFFF0000) | (af & 0xFFFF)) as i32;
            mf[i][j * 2] = e1 as f32 / 65536.0;
            mf[i][j * 2 + 1] = e2 as f32 / 65536.0;
            j += 1;
        }
        i += 1;
    }
    mf
}

/// Multiply a row vector `[x y z w]` by a matrix (the RSP's
/// convention: `v' = v * M`, matching `gSPMatrix` usage where
/// the modelview is applied to vertices as row vectors).
pub fn transform_point(m: &[[f32; 4]; 4], p: [f32; 3]) -> [f32; 4] {
    let mut out: [f32; 4] = [0.0; 4];
    let mut j = 0usize;
    while j < 4 {
        out[j] = p[0] * m[0][j] + p[1] * m[1][j] + p[2] * m[2][j] + m[3][j];
        j += 1;
    }
    out
}

