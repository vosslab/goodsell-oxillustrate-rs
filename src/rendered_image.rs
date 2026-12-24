use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use image::{ExtendedColorType, ImageEncoder};

use crate::{Error, MAX_PIXELS};

#[derive(Clone, Debug, Eq, PartialEq)]
/// Owned RGB raster with optional straight alpha and print resolution for PNG/WebP encoding.
pub struct RenderedImage {
    /// Raster width in pixels.
    pub width: u32,
    /// Raster height in pixels.
    pub height: u32,
    /// Print resolution in pixels per inch, encoded without resampling.
    pub dpi: u32,
    /// RGB bytes, top-to-bottom rows and left-to-right columns.
    pub pixels: Vec<u8>,
    /// One unassociated alpha byte per pixel; None means fully opaque RGB.
    pub alpha: Option<Vec<u8>>,
}

enum Format {
    Png,
    WebP,
    LosslessWebP,
}

impl RenderedImage {
    /// Save as PNG or quality-90 WebP according to the case-insensitive filename extension.
    ///
    /// # Errors
    /// Returns `Error::Settings` for an unsupported extension, or the errors from `save_png`.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), Error> {
        let path = path.as_ref();
        match path
            .extension()
            .and_then(|value| value.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("png") => self.save_png(path),
            Some("webp") => self.save_webp(path),
            _ => Err(Error::Settings(
                "output filename must end in .png or .webp".into(),
            )),
        }
    }

    /// Encode quality-90 WebP, preserving alpha and atomically replacing the destination.
    ///
    /// # Errors
    /// Returns the same validation, I/O, and encoding error categories as `save_png`.
    pub fn save_webp(&self, path: impl AsRef<Path>) -> Result<(), Error> {
        self.save_format(path.as_ref(), Format::WebP)
    }

    /// Save WebP with exact RGB and alpha bytes, including invisible pixels.
    pub fn save_webp_lossless(&self, path: impl AsRef<Path>) -> Result<(), Error> {
        self.save_format(path.as_ref(), Format::LosslessWebP)
    }

    /// Encode PNG to a sibling temporary file, then atomically replace the destination.
    /// Existing output is preserved if validation, encoding, or flushing fails.
    ///
    /// # Errors
    /// Returns `Error::Settings` if DPI is invalid or dimensions do not match buffers/pixel limit,
    /// `Error::Io` if temporary-file creation, flushing, or replacement fails, and
    /// `Error::Image` if encoding fails or `Error::Allocation` if RGBA packing cannot allocate.
    pub fn save_png(&self, path: impl AsRef<Path>) -> Result<(), Error> {
        self.save_format(path.as_ref(), Format::Png)
    }

    fn save_format(&self, path: &Path, format: Format) -> Result<(), Error> {
        let density = crate::settings::pixels_per_meter(self.dpi)?;
        let count = (self.width as usize).checked_mul(self.height as usize);
        if self.width == 0
            || self.height == 0
            || count.is_none_or(|count| {
                count > MAX_PIXELS
                    || count.checked_mul(3) != Some(self.pixels.len())
                    || self
                        .alpha
                        .as_ref()
                        .is_some_and(|alpha| alpha.len() != count)
            })
        {
            return Err(Error::Settings(
                "image dimensions must match the RGB/alpha byte counts and pixel budget".into(),
            ));
        }
        let mut rgba = Vec::new();
        let (bytes, color) = if let Some(alpha) = &self.alpha {
            let count = alpha.len().checked_mul(4).ok_or(Error::Allocation {
                width: self.width,
                height: self.height,
            })?;
            rgba.try_reserve_exact(count)
                .map_err(|_| Error::Allocation {
                    width: self.width,
                    height: self.height,
                })?;
            for (rgb, alpha) in self.pixels.as_chunks::<3>().0.iter().zip(alpha) {
                rgba.extend_from_slice(rgb);
                rgba.push(*alpha);
            }
            (rgba.as_slice(), ExtendedColorType::Rgba8)
        } else {
            (self.pixels.as_slice(), ExtendedColorType::Rgb8)
        };
        write_atomic(path, |mut file| {
            match format {
                Format::Png => {
                    let mut encoder = png::Encoder::new(&mut file, self.width, self.height);
                    encoder.set_color(if self.alpha.is_some() {
                        png::ColorType::Rgba
                    } else {
                        png::ColorType::Rgb
                    });
                    encoder.set_depth(png::BitDepth::Eight);
                    encoder.set_pixel_dims(Some(png::PixelDimensions {
                        xppu: density,
                        yppu: density,
                        unit: png::Unit::Meter,
                    }));
                    encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
                    let mut writer = encoder
                        .write_header()
                        .map_err(|error| Error::Image(Box::new(error)))?;
                    writer
                        .write_image_data(bytes)
                        .map_err(|error| Error::Image(Box::new(error)))?;
                    writer
                        .finish()
                        .map_err(|error| Error::Image(Box::new(error)))?;
                }
                Format::WebP => {
                    if self.width > 16383 || self.height > 16383 {
                        return Err(Error::Image(
                            "WebP dimensions cannot exceed 16383 pixels".into(),
                        ));
                    }
                    let layout = if self.alpha.is_some() {
                        webp::PixelLayout::Rgba
                    } else {
                        webp::PixelLayout::Rgb
                    };
                    let encoded = webp::Encoder::new(bytes, layout, self.width, self.height)
                        .encode_simple(false, 90.0)
                        .map_err(|error| {
                            Error::Image(format!("WebP encoding failed: {error:?}").into())
                        })?;
                    self.write_webp_with_dpi(file, &encoded)
                        .map_err(|source| Error::Io {
                            path: path.to_owned(),
                            source,
                        })?;
                }
                Format::LosslessWebP => {
                    let mut encoder = image::codecs::webp::WebPEncoder::new_lossless(&mut file);
                    encoder
                        .set_exif_metadata(resolution_exif(self.dpi))
                        .map_err(|error| Error::Image(Box::new(error)))?;
                    encoder
                        .write_image(bytes, self.width, self.height, color)
                        .map_err(|error| Error::Image(Box::new(error)))?;
                }
            }
            Ok(())
        })
    }
    // libwebp emits a simple VP8 frame for opaque images or VP8X + ALPH + VP8
    // for transparency. Preserve the compressed chunks and add the EXIF flag.
    fn write_webp_with_dpi(&self, file: &mut fs::File, encoded: &[u8]) -> std::io::Result<()> {
        let (flags, chunks) = match encoded.get(12..16) {
            Some(b"VP8 ") => (0, &encoded[12..]),
            Some(b"VP8X") if encoded.len() >= 30 => (encoded[20], &encoded[30..]),
            _ => return Err(std::io::Error::other("unexpected WebP encoder output")),
        };
        let exif = resolution_exif(self.dpi);
        // RIFF size includes WEBP, the 18-byte VP8X chunk and the even-sized TIFF payload.
        let size = 4 + 18 + chunks.len() + 8 + exif.len();
        file.write_all(b"RIFF")?;
        file.write_all(&(size as u32).to_le_bytes())?;
        file.write_all(b"WEBPVP8X")?;
        file.write_all(&10_u32.to_le_bytes())?;
        file.write_all(&[flags | 0x08, 0, 0, 0])?;
        for dimension in [self.width, self.height] {
            file.write_all(&(dimension - 1).to_le_bytes()[..3])?;
        }
        file.write_all(chunks)?;
        file.write_all(b"EXIF")?;
        file.write_all(&(exif.len() as u32).to_le_bytes())?;
        file.write_all(&exif)
    }
}

pub(crate) fn write_atomic(
    path: &Path,
    encode: impl FnOnce(&mut fs::File) -> Result<(), Error>,
) -> Result<(), Error> {
    let file_name = path
        .file_name()
        .ok_or_else(|| Error::Settings("image output must name a file".into()))?;
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let io_error = |source| Error::Io {
        path: path.to_owned(),
        source,
    };
    for _ in 0..16 {
        let mut temp_name = file_name.to_os_string();
        temp_name.push(format!(
            ".{}.{}.tmp",
            std::process::id(),
            NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
        ));
        let temporary = path.with_file_name(temp_name);
        let mut file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
        {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(io_error(error)),
        };
        let result = (|| {
            encode(&mut file)?;
            file.flush().map_err(io_error)?;
            drop(file);
            fs::rename(&temporary, path).map_err(io_error)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        return result;
    }
    Err(io_error(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "temporary image name collisions; remove stale sibling .tmp files and retry",
    )))
}

fn resolution_exif(dpi: u32) -> Vec<u8> {
    // Little-endian TIFF IFD: XResolution, YResolution, and ResolutionUnit=inches.
    let mut exif = b"II\x2a\0\x08\0\0\0\x03\0".to_vec();
    for (tag, field_type, value) in [(0x011a_u16, 5_u16, 50_u32), (0x011b, 5, 58), (0x0128, 3, 2)] {
        exif.extend_from_slice(&tag.to_le_bytes());
        exif.extend_from_slice(&field_type.to_le_bytes());
        exif.extend_from_slice(&1_u32.to_le_bytes());
        exif.extend_from_slice(&value.to_le_bytes());
    }
    exif.extend_from_slice(&0_u32.to_le_bytes());
    for _ in 0..2 {
        exif.extend_from_slice(&dpi.to_le_bytes());
        exif.extend_from_slice(&1_u32.to_le_bytes());
    }
    exif
}
