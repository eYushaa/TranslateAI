//! Ekran görüntüsü (OCR alanı seçimi için).

use windows::core::BOOL;
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::*;

#[derive(Clone)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    /// Üstten alta BGRA.
    pub bgra: Vec<u8>,
}

#[derive(Clone, Copy, Debug)]
pub struct Monitor {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

pub fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn add(_: HMONITOR, _: HDC, r: *mut RECT, out: LPARAM) -> BOOL {
        let r = &*r;
        (*(out.0 as *mut Vec<Monitor>)).push(Monitor { x: r.left, y: r.top, width: (r.right - r.left) as u32, height: (r.bottom - r.top) as u32 });
        true.into()
    }
    let mut out: Vec<Monitor> = Vec::new();
    let _ = unsafe { EnumDisplayMonitors(None, None, Some(add), LPARAM(&mut out as *mut _ as isize)) };
    out
}

pub fn capture(m: Monitor) -> Option<Image> {
    unsafe {
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let bmp = CreateCompatibleBitmap(screen, m.width as i32, m.height as i32);
        let old = SelectObject(dc, bmp.into());
        let copied = BitBlt(dc, 0, 0, m.width as i32, m.height as i32, Some(screen), m.x, m.y, SRCCOPY | CAPTUREBLT).is_ok();
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: m.width as i32,
                biHeight: -(m.height as i32),
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bgra = vec![0u8; m.width as usize * m.height as usize * 4];
        SelectObject(dc, old);
        let lines = GetDIBits(dc, bmp, 0, m.height, Some(bgra.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        if !copied || lines == 0 {
            return None;
        }
        bgra.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        Some(Image { width: m.width, height: m.height, bgra })
    }
}

impl Image {
    pub fn crop(&self, x: u32, y: u32, w: u32, h: u32) -> Option<Image> {
        let (x, y) = (x.min(self.width), y.min(self.height));
        let (w, h) = (w.min(self.width - x), h.min(self.height - y));
        if w < 4 || h < 4 {
            return None;
        }
        let mut bgra = Vec::with_capacity((w * h * 4) as usize);
        for row in y..y + h {
            let start = ((row * self.width + x) * 4) as usize;
            bgra.extend_from_slice(&self.bgra[start..start + (w * 4) as usize]);
        }
        Some(Image { width: w, height: h, bgra })
    }

    pub fn png(&self) -> Vec<u8> {
        let mut rgb = Vec::with_capacity((self.width * self.height * 3) as usize);
        for p in self.bgra.chunks_exact(4) {
            rgb.extend_from_slice(&[p[2], p[1], p[0]]);
        }
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, self.width, self.height);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        if let Ok(mut w) = enc.write_header() {
            let _ = w.write_image_data(&rgb);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crops_inside_bounds() {
        let img = Image { width: 10, height: 10, bgra: (0..400).map(|i| (i / 4) as u8).collect() };
        let c = img.crop(5, 5, 100, 4).unwrap();
        assert_eq!((c.width, c.height, c.bgra[0]), (5, 4, 55));
        assert!(img.crop(9, 9, 10, 10).is_none());
        assert!(img.png().starts_with(b"\x89PNG"));
    }
}
