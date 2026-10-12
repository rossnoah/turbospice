//! SVG to PNG for the app's image export (schematic and plot PNG, Copy Image).
//!
//! The app already writes every drawing as SVG; rasterising that here instead
//! of reading pixels back from a browser canvas keeps PNG export working where
//! the browser blocks canvas readback (Firefox's `privacy.resistFingerprinting`
//! returns a placeholder image), and makes the output identical everywhere.
//!
//! Text uses the bundled Arimo (SIL OFL 1.1), subset to Latin-1, Greek and
//! common symbols, with a DejaVu Sans symbols subset for the glyphs Arimo
//! lacks (`fonts/README.md`). Arimo has Arial's metrics, so text laid out for
//! Arial or Helvetica (the app's defaults) keeps its widths. Every
//! font-family resolves to it, bold included.

use std::sync::{Arc, OnceLock};

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{self, fontdb};

const REGULAR: &[u8] = include_bytes!("../fonts/Arimo-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../fonts/Arimo-Bold.ttf");
const SYMBOLS: &[u8] = include_bytes!("../fonts/DejaVuSans-Symbols.ttf");
const FAMILY: &str = "Arimo";

/// Largest image side, in pixels.
pub const MAX_SIDE: u32 = 16_384;
/// Largest image area, in pixels (about 1 GB of RGBA).
pub const MAX_PIXELS: u64 = 260_000_000;

#[derive(Debug, thiserror::Error)]
pub enum RasterError {
    #[error("invalid SVG: {0}")]
    Svg(#[from] usvg::Error),
    #[error("invalid scale {0}")]
    Scale(f32),
    #[error("image too large: {0} × {1} px")]
    TooLarge(u32, u32),
    #[error("PNG encoding failed: {0}")]
    Png(String),
}

fn fonts() -> Arc<fontdb::Database> {
    static DB: OnceLock<Arc<fontdb::Database>> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = fontdb::Database::new();
        db.load_font_data(REGULAR.to_vec());
        db.load_font_data(BOLD.to_vec());
        // Found by resvg's fallback search for characters Arimo lacks.
        db.load_font_data(SYMBOLS.to_vec());
        // Unknown names (Arial, Helvetica, Menlo...) fall back to the serif family.
        db.set_serif_family(FAMILY);
        db.set_sans_serif_family(FAMILY);
        db.set_monospace_family(FAMILY);
        db.set_cursive_family(FAMILY);
        db.set_fantasy_family(FAMILY);
        Arc::new(db)
    })
    .clone()
}

/// Rasterise an SVG document at `scale` output pixels per SVG pixel and encode it as PNG.
pub fn svg_to_png(svg: &[u8], scale: f32) -> Result<Vec<u8>, RasterError> {
    if !(scale.is_finite() && scale > 0.0) {
        return Err(RasterError::Scale(scale));
    }
    let opt = usvg::Options {
        font_family: FAMILY.into(),
        fontdb: fonts(),
        ..Default::default()
    };
    let tree = usvg::Tree::from_data(svg, &opt)?;
    let size = tree.size();
    let w = (size.width() * scale).ceil().max(1.0) as u32;
    let h = (size.height() * scale).ceil().max(1.0) as u32;
    if w > MAX_SIDE || h > MAX_SIDE || u64::from(w) * u64::from(h) > MAX_PIXELS {
        return Err(RasterError::TooLarge(w, h));
    }
    let mut pixmap = Pixmap::new(w, h).ok_or(RasterError::TooLarge(w, h))?;
    resvg::render(
        &tree,
        Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    pixmap
        .encode_png()
        .map_err(|e| RasterError::Png(e.to_string()))
}

/// The C ABI of `raster.wasm` (`app/src/raster/raster.ts`): copy the SVG in
/// with `raster_alloc`, call `raster_svg_to_png`, then read the PNG (status 0)
/// or the error text (status 1) at `raster_out_ptr` / `raster_out_len`.
#[cfg(target_family = "wasm")]
mod wasm {
    use std::cell::RefCell;

    thread_local! {
        static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn raster_alloc(len: usize) -> *mut u8 {
        let mut v = vec![0u8; len];
        let p = v.as_mut_ptr();
        std::mem::forget(v);
        p
    }

    /// # Safety
    /// `ptr` and `len` must come from one `raster_alloc` call, freed once.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn raster_free(ptr: *mut u8, len: usize) {
        // SAFETY: the caller passes back exactly what raster_alloc returned
        // (a forgotten Vec<u8> of length and capacity `len`).
        drop(unsafe { Vec::from_raw_parts(ptr, len, len) });
    }

    /// # Safety
    /// `ptr` must point at `len` initialised bytes (a `raster_alloc` buffer).
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn raster_svg_to_png(ptr: *const u8, len: usize, scale: f32) -> u32 {
        // SAFETY: the caller wrote `len` bytes at `ptr`, allocated by raster_alloc.
        let svg = unsafe { std::slice::from_raw_parts(ptr, len) };
        let (status, out) = match super::svg_to_png(svg, scale) {
            Ok(png) => (0, png),
            Err(e) => (1, e.to_string().into_bytes()),
        };
        OUT.with(|o| *o.borrow_mut() = out);
        status
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn raster_out_ptr() -> *const u8 {
        OUT.with(|o| o.borrow().as_ptr())
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn raster_out_len() -> usize {
        OUT.with(|o| o.borrow().len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (width, height, RGBA pixels) of a PNG.
    fn decode(png: &[u8]) -> (u32, u32, Vec<u8>) {
        let mut r = png::Decoder::new(png).read_info().unwrap();
        let mut buf = vec![0; r.output_buffer_size()];
        let info = r.next_frame(&mut buf).unwrap();
        assert_eq!(info.color_type, png::ColorType::Rgba);
        buf.truncate(info.buffer_size());
        (info.width, info.height, buf)
    }

    /// Pixels darker than mid-grey.
    fn ink(rgba: &[u8]) -> usize {
        rgba.chunks(4)
            .filter(|p| u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) < 384 && p[3] > 128)
            .count()
    }

    fn text_svg(family: &str, weight: &str, text: &str) -> String {
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="40"><rect width="100%" height="100%" fill="#fff"/><text x="4" y="28" font-family="{family}" font-size="24" font-weight="{weight}" fill="#000">{text}</text></svg>"##
        )
    }

    #[test]
    fn renders_shapes_at_scale() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"><rect width="100%" height="100%" fill="#fff"/><rect x="0" y="0" width="10" height="10" fill="#f00"/></svg>"##;
        let (w, h, px) = decode(&svg_to_png(svg, 2.0).unwrap());
        assert_eq!((w, h), (40, 20));
        assert_eq!(&px[0..4], &[255, 0, 0, 255]);
        let right = ((10 * w + 39) * 4) as usize;
        assert_eq!(&px[right..right + 4], &[255, 255, 255, 255]);
    }

    #[test]
    fn draws_text_with_the_bundled_font_for_any_family() {
        for family in [
            "Arial",
            "Helvetica, sans-serif",
            "Menlo, monospace",
            "NoSuchFont",
        ] {
            let (_, _, px) =
                decode(&svg_to_png(text_svg(family, "normal", "R1 1k").as_bytes(), 1.0).unwrap());
            assert!(ink(&px) > 100, "{family}: no text drawn");
        }
    }

    #[test]
    fn bold_is_heavier() {
        let regular = ink(&decode(
            &svg_to_png(text_svg("Arial", "normal", "100n").as_bytes(), 1.0).unwrap(),
        )
        .2);
        let bold =
            ink(&decode(&svg_to_png(text_svg("Arial", "bold", "100n").as_bytes(), 1.0).unwrap()).2);
        assert!(bold > regular * 11 / 10, "bold {bold} vs regular {regular}");
    }

    #[test]
    fn symbols_are_in_the_subset() {
        for text in ["µΩ°±", "−₂…·", "∠", "◇", "▲▼"] {
            let (_, _, px) =
                decode(&svg_to_png(text_svg("Arial", "normal", text).as_bytes(), 1.0).unwrap());
            assert!(ink(&px) > 20, "{text}: not drawn");
        }
    }

    #[test]
    fn rejects_bad_input() {
        assert!(matches!(
            svg_to_png(b"not svg", 1.0),
            Err(RasterError::Svg(_))
        ));
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"/>"#;
        assert!(matches!(svg_to_png(svg, 0.0), Err(RasterError::Scale(_))));
        assert!(matches!(
            svg_to_png(svg, f32::NAN),
            Err(RasterError::Scale(_))
        ));
        assert!(matches!(
            svg_to_png(svg, 5000.0),
            Err(RasterError::TooLarge(..))
        ));
    }
}
