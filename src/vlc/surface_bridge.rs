use std::ffi::{c_char, c_uint, c_void};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Mutex;

use rune::native_surface::macos::PixelBuffer;
use rune::native_surface::{ByteFrame, ColorInfo, Format, Matrix, Transfer};
use rune::{ColorGamut, NativeSurface};

use super::EngineEvent;

const RING_SLOTS: usize = 3;

struct BridgeBuffers {
    width: u32,
    height: u32,
    slots: [Vec<u8>; RING_SLOTS],
    next_slot: usize,
}

impl BridgeBuffers {
    fn new() -> Self {
        Self {
            width: 0,
            height: 0,
            slots: [Vec::new(), Vec::new(), Vec::new()],
            next_slot: 0,
        }
    }

    fn configure(&mut self, width: u32, height: u32) -> usize {
        self.width = width;
        self.height = height;
        let byte_len = (width as usize).saturating_mul(height as usize).saturating_mul(4);
        for slot in &mut self.slots {
            slot.resize(byte_len, 0);
        }
        self.next_slot = 0;
        byte_len
    }
}

/// Shared state passed as `opaque` to `libvlc_video_set_callbacks`.
pub struct SurfaceBridge {
    surface: NativeSurface,
    event_tx: Sender<EngineEvent>,
    frame_id: AtomicU64,
    buffers: Mutex<BridgeBuffers>,
}

impl SurfaceBridge {
    pub fn new(surface: NativeSurface, event_tx: Sender<EngineEvent>) -> Box<Self> {
        Box::new(Self {
            surface,
            event_tx,
            frame_id: AtomicU64::new(1),
            buffers: Mutex::new(BridgeBuffers::new()),
        })
    }

    /// Push a BGRX byte buffer into Rune's macOS `IOSurface`-backed `PixelBuffer`.
    pub fn push_bgrx_frame(&self, width: u32, height: u32, bytes: Vec<u8>) {
        if width == 0 || height == 0 || width > 16384 || height > 16384 {
            return;
        }
        let expected = (width as usize) * (height as usize) * 4;
        if bytes.len() != expected {
            return;
        }
        let frame = ByteFrame {
            width,
            height,
            format: Format::Bgra,
            color: ColorInfo {
                matrix: Matrix::Bt709,
                transfer: Transfer::Srgb,
                gamut: ColorGamut::Srgb,
            },
            planes: [bytes, Vec::new()],
        };
        match PixelBuffer::from_bytes(&frame) {
            Ok(pb) => {
                let id = self.frame_id.fetch_add(1, Ordering::Relaxed);
                let _ = self.surface.push(pb, id);
            }
            Err(err) => {
                eprintln!("[ansuz] PixelBuffer::from_bytes failed ({width}x{height}): {err}");
            }
        }
    }
}

/// `libvlc_video_format_cb`: negotiates tightly-packed RV32 (`BGRX`) so `PixelBuffer::from_bytes`
/// imports frames with zero row repacking.
pub unsafe extern "C" fn vlc_video_format_cb(
    opaque: *mut *mut c_void,
    chroma: *mut c_char,
    width: *mut c_uint,
    height: *mut c_uint,
    pitches: *mut c_uint,
    lines: *mut c_uint,
) -> c_uint {
    if opaque.is_null() || unsafe { (*opaque).is_null() } || chroma.is_null() {
        return 0;
    }
    let bridge = unsafe { &*((*opaque) as *const SurfaceBridge) };
    // VLC 4 vmem passes 2-element arrays: [coded, visible]
    let (w, h) = unsafe {
        let vis_w = *width.add(1);
        let vis_h = *height.add(1);
        let cw = if vis_w > 0 { vis_w } else { *width };
        let ch = if vis_h > 0 { vis_h } else { *height };
        (cw.clamp(2, 16384), ch.clamp(2, 16384))
    };
    unsafe {
        // Request BGRA (little-endian 32-bit BGRX/BGRA on Apple Silicon)
        let bgra = b"BGRA";
        for (i, &b) in bgra.iter().enumerate() {
            *chroma.add(i) = b as c_char;
        }
        *width = w;
        *height = h;
        *pitches = w * 4;
        *lines = h;
    }
    if let Ok(mut guard) = bridge.buffers.lock() {
        guard.configure(w, h);
    }
    let _ = bridge
        .event_tx
        .send(EngineEvent::VideoDimensionsChanged { width: w, height: h });
    RING_SLOTS as c_uint
}

pub unsafe extern "C" fn vlc_video_cleanup_cb(opaque: *mut c_void) {
    if opaque.is_null() {
        return;
    }
    let bridge = unsafe { &*(opaque as *const SurfaceBridge) };
    if let Ok(mut guard) = bridge.buffers.lock() {
        guard.width = 0;
        guard.height = 0;
        for slot in &mut guard.slots {
            slot.clear();
        }
    }
}

pub unsafe extern "C" fn vlc_video_lock_cb(
    opaque: *mut c_void,
    planes: *mut *mut c_void,
) -> *mut c_void {
    if opaque.is_null() || planes.is_null() {
        return std::ptr::null_mut();
    }
    let bridge = unsafe { &*(opaque as *const SurfaceBridge) };
    if let Ok(mut guard) = bridge.buffers.lock() {
        let idx = guard.next_slot % RING_SLOTS;
        guard.next_slot = (idx + 1) % RING_SLOTS;
        let ptr = guard.slots[idx].as_mut_ptr() as *mut c_void;
        unsafe {
            *planes = ptr;
        }
        return (idx + 1) as *mut c_void;
    }
    std::ptr::null_mut()
}

pub unsafe extern "C" fn vlc_video_unlock_cb(
    _opaque: *mut c_void,
    _picture: *mut c_void,
    _planes: *const *mut c_void,
) {
}

pub unsafe extern "C" fn vlc_video_display_cb(opaque: *mut c_void, picture: *mut c_void) {
    if opaque.is_null() || picture.is_null() {
        return;
    }
    let bridge = unsafe { &*(opaque as *const SurfaceBridge) };
    let idx = (picture as usize).saturating_sub(1);
    if idx >= RING_SLOTS {
        return;
    }
    let frame_copy = if let Ok(guard) = bridge.buffers.lock() {
        if guard.width == 0 || guard.height == 0 {
            None
        } else {
            Some((guard.width, guard.height, guard.slots[idx].clone()))
        }
    } else {
        None
    };

    if let Some((w, h, bytes)) = frame_copy {
        bridge.push_bgrx_frame(w, h, bytes);
    }
}

/// Generates a stylish dark cinema placeholder frame for deterministic headless snapshots & tests.
pub fn make_demo_cinema_frame(width: u32, height: u32) -> ByteFrame {
    let w = width as usize;
    let h = height as usize;
    let mut bgrx = vec![0u8; w * h * 4];

    for y in 0..h {
        let ny = y as f32 / h as f32;
        for x in 0..w {
            let nx = x as f32 / w as f32;
            // Atmospheric twilight cinema scene: deep navy sky, warm amber horizon glow, dark silhouettes
            let dx = nx - 0.56;
            let dy = ny - 0.52;
            let dist = (dx * dx * 1.4 + dy * dy * 2.2).sqrt();
            let glow = (1.0 - (dist * 1.8).min(1.0)).powf(2.2);

            let mut r = 14.0 + ny * 18.0 + glow * 195.0;
            let mut g = 18.0 + ny * 16.0 + glow * 102.0;
            let mut b = 28.0 + (1.0 - ny) * 26.0 + glow * 34.0;

            // Mountain ridge silhouette
            let ridge = 0.66
                - 0.09 * ((nx * 5.2).sin() * 0.5 + 0.5)
                - 0.05 * ((nx * 13.0 + 1.1).cos() * 0.5 + 0.5);
            if ny > ridge {
                let shade = ((ny - ridge) * 4.0).clamp(0.0, 1.0);
                r = 12.0 + (1.0 - shade) * 18.0;
                g = 13.0 + (1.0 - shade) * 12.0;
                b = 18.0 + (1.0 - shade) * 14.0;
            }

            // Subtle cinema letterbox framing lines
            if y < 6 || y >= h - 6 {
                r *= 0.4;
                g *= 0.4;
                b *= 0.4;
            }

            let i = (y * w + x) * 4;
            bgrx[i] = b.clamp(0.0, 255.0) as u8;
            bgrx[i + 1] = g.clamp(0.0, 255.0) as u8;
            bgrx[i + 2] = r.clamp(0.0, 255.0) as u8;
            bgrx[i + 3] = 255;
        }
    }

    ByteFrame {
        width,
        height,
        format: Format::Bgra,
        color: ColorInfo {
            matrix: Matrix::Bt709,
            transfer: Transfer::Srgb,
            gamut: ColorGamut::Srgb,
        },
        planes: [bgrx, Vec::new()],
    }
}

/// Optional headless-only BGRA frame reel (`ANSUZ_DEMO_BGRA_PATH`) for deterministic README demos.
pub struct DemoVideoReel {
    file: std::fs::File,
    width: u32,
    height: u32,
    frame_bytes: usize,
    total_frames: usize,
    next_frame: usize,
    seq: u64,
}

impl DemoVideoReel {
    pub fn from_env() -> Option<Self> {
        let path = std::env::var("ANSUZ_DEMO_BGRA_PATH").ok()?;
        let file = std::fs::File::open(&path).ok()?;
        let width = std::env::var("ANSUZ_DEMO_WIDTH")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(960);
        let height = std::env::var("ANSUZ_DEMO_HEIGHT")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(540);
        let frame_bytes = (width as usize).saturating_mul(height as usize).saturating_mul(4);
        let file_len = file.metadata().ok()?.len() as usize;
        let total_frames = if frame_bytes > 0 {
            file_len / frame_bytes
        } else {
            0
        };
        if total_frames == 0 {
            return None;
        }
        Some(Self {
            file,
            width,
            height,
            frame_bytes,
            total_frames,
            next_frame: 0,
            seq: 2,
        })
    }

    pub fn push_next(&mut self, surface: &NativeSurface) -> bool {
        use std::io::{Read, Seek, SeekFrom};
        let offset = (self.next_frame * self.frame_bytes) as u64;
        if self.file.seek(SeekFrom::Start(offset)).is_err() {
            return false;
        }
        let mut buf = vec![0u8; self.frame_bytes];
        if self.file.read_exact(&mut buf).is_err() {
            return false;
        }
        self.next_frame = (self.next_frame + 1) % self.total_frames;
        let frame = ByteFrame {
            width: self.width,
            height: self.height,
            format: Format::Bgra,
            color: ColorInfo {
                matrix: Matrix::Bt709,
                transfer: Transfer::Srgb,
                gamut: ColorGamut::Srgb,
            },
            planes: [buf, Vec::new()],
        };
        if let Ok(pb) = PixelBuffer::from_bytes(&frame) {
            let id = self.seq;
            self.seq += 1;
            let _ = surface.push(pb, id);
            true
        } else {
            false
        }
    }
}
