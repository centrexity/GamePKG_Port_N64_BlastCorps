//! RDP state: the color-image / framebuffer target.
//!
//! Source: `hd.c` (`gDPSetColorImage(..., 320, ...)` on the
//! double-buffered `D_hd_code_80358050[2]`) and `sched.c`
//! (`osViSwapBuffer`). The RDP draws into a 320-wide RGBA16
//! framebuffer; the VI displays it. The port reproduces the same
//! target and hands the finished frame to the host present path.

/// Internal framebuffer width in pixels (VI width).
pub const RDP_WIDTH: u32 = 320;
/// Internal framebuffer height in pixels (VI height, NTSC LAN1).
pub const RDP_HEIGHT: u32 = 240;
/// Bytes per pixel for RGBA16.
pub const RDP_BYTES_PER_PIXEL: u32 = 2;
/// Bytes per framebuffer scanline.
pub const RDP_STRIDE_BYTES: u32 = RDP_WIDTH * RDP_BYTES_PER_PIXEL;
/// Bytes per framebuffer (one buffer of the double buffer).
pub const RDP_FRAME_BYTES: u32 = RDP_STRIDE_BYTES * RDP_HEIGHT;

/// N64 image formats used by `gDPSetColorImage`.
pub enum ImageFormat {
    Rgba,
    Yuv,
    Ci,
    Ia,
    I,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for ImageFormat {
    fn clone(&self) -> Self {
        match self {
            Self::Rgba => Self::Rgba,
            Self::Yuv => Self::Yuv,
            Self::Ci => Self::Ci,
            Self::Ia => Self::Ia,
            Self::I => Self::I,
        }
    }
}
impl Copy for ImageFormat {}
impl core::fmt::Debug for ImageFormat {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Rgba => f.write_str("Rgba"),
            Self::Yuv => f.write_str("Yuv"),
            Self::Ci => f.write_str("Ci"),
            Self::Ia => f.write_str("Ia"),
            Self::I => f.write_str("I"),
        }
    }
}
impl PartialEq for ImageFormat {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Rgba, Self::Rgba) => true,
            (Self::Yuv, Self::Yuv) => true,
            (Self::Ci, Self::Ci) => true,
            (Self::Ia, Self::Ia) => true,
            (Self::I, Self::I) => true,
            _ => false,
        }
    }
}
impl Eq for ImageFormat {}

/// N64 image sizes used by `gDPSetColorImage`.
pub enum ImageSize {
    FourBit,
    EightBit,
    SixteenBit,
    ThirtyTwoBit,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for ImageSize {
    fn clone(&self) -> Self {
        match self {
            Self::FourBit => Self::FourBit,
            Self::EightBit => Self::EightBit,
            Self::SixteenBit => Self::SixteenBit,
            Self::ThirtyTwoBit => Self::ThirtyTwoBit,
        }
    }
}
impl Copy for ImageSize {}
impl core::fmt::Debug for ImageSize {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::FourBit => f.write_str("FourBit"),
            Self::EightBit => f.write_str("EightBit"),
            Self::SixteenBit => f.write_str("SixteenBit"),
            Self::ThirtyTwoBit => f.write_str("ThirtyTwoBit"),
        }
    }
}
impl PartialEq for ImageSize {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::FourBit, Self::FourBit) => true,
            (Self::EightBit, Self::EightBit) => true,
            (Self::SixteenBit, Self::SixteenBit) => true,
            (Self::ThirtyTwoBit, Self::ThirtyTwoBit) => true,
            _ => false,
        }
    }
}
impl Eq for ImageSize {}

impl ImageSize {
    pub fn bytes_per_pixel(&self) -> u32 {
        if *self == ImageSize::FourBit {
            1
        } else if *self == ImageSize::EightBit {
            1
        } else if *self == ImageSize::SixteenBit {
            2
        } else {
            4
        }
    }
}

/// The RDP color-image target: format, size, width, and which of
/// the two framebuffers is currently being drawn.
pub struct ColorImage {
    pub format: ImageFormat,
    pub size: ImageSize,
    pub width: u32,
    pub buffer: usize,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for ColorImage {
    fn clone(&self) -> Self {
        Self {
            format: self.format.clone(),
            size: self.size.clone(),
            width: self.width.clone(),
            buffer: self.buffer.clone(),
        }
    }
}
impl Copy for ColorImage {}
impl core::fmt::Debug for ColorImage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ColorImage")
            .field("format", &self.format)
            .field("size", &self.size)
            .field("width", &self.width)
            .field("buffer", &self.buffer)
            .finish()
    }
}
impl PartialEq for ColorImage {
    fn eq(&self, other: &Self) -> bool {
        self.format == other.format && self.size == other.size && self.width == other.width && self.buffer == other.buffer
    }
}
impl Eq for ColorImage {}

impl ColorImage {
    /// The game's real target: RGBA, 16-bit, 320 wide.
    pub fn game_default(buffer: usize) -> ColorImage {
        ColorImage {
            format: ImageFormat::Rgba,
            size: ImageSize::SixteenBit,
            width: RDP_WIDTH,
            buffer: buffer % 2,
        }
    }

    /// Bytes for one scanline of this target.
    pub fn stride_bytes(&self) -> u32 {
        self.width * self.size.bytes_per_pixel()
    }
}

/// Double-buffer swap: returns the buffer the VI will display
/// next (the one just finished) and the buffer the RDP draws next.
pub fn swap_buffers(current: usize) -> (usize, usize) {
    let display = current % 2;
    let draw = (current + 1) % 2;
    (display, draw)
}

