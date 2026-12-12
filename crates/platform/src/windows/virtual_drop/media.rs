//! A screenshot or other media copied without a file name. Save one representation as an
//! in-memory virtual file, so paste gets the same progress, conflict handling and undo.

use std::io::Cursor;
use std::sync::LazyLock;

use image::codecs::bmp::BmpDecoder;
use image::{DynamicImage, ImageDecoder as _, ImageFormat, ImageReader};
use windows::Win32::Foundation::HGLOBAL;
use windows::Win32::System::DataExchange::{
    GetClipboardData, GetPriorityClipboardFormat, IsClipboardFormatAvailable,
};
use windows::Win32::System::Memory::GlobalSize;
use windows::Win32::System::Ole::{CF_DIB, CF_DIBV5, CF_RIFF, CF_TIFF, CF_WAVE};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::core::w;

use super::{Fetched, Item, Source, VirtualDrop, global_bytes, registered};
use crate::error::PlatformError;
use crate::windows::fileops::OpenedClipboard;

// Bound both the clipboard copy and the pixels a bitmap header can ask us to allocate.
const MAX_BYTES: usize = 512 << 20;

// Keep original encodings (including animation) before a still PNG or a Windows bitmap.
// Only formats backed by HGLOBAL belong here. Windows supplies DIB for CF_BITMAP too.
static FORMATS: LazyLock<Vec<u32>> = LazyLock::new(|| {
    [
        registered(w!("video/mp4")),
        registered(w!("video/x-msvideo")),
        registered(w!("video/avi")),
        CF_WAVE.0,
        registered(w!("audio/wav")),
        registered(w!("audio/x-wav")),
        CF_RIFF.0,
        registered(w!("GIF")),
        registered(w!("image/gif")),
        registered(w!("WebP")),
        registered(w!("image/webp")),
        registered(w!("PNG")),
        registered(w!("image/png")),
        registered(w!("JFIF")),
        registered(w!("JPEG")),
        registered(w!("JPG")),
        registered(w!("image/jpeg")),
        registered(w!("image/jpg")),
        registered(w!("image/bmp")),
        CF_TIFF.0,
        registered(w!("image/tiff")),
        CF_DIBV5.0,
        CF_DIB.0,
    ]
    .into_iter()
    .filter(|&id| id != 0)
    .map(u32::from)
    .collect()
});

pub(super) fn available() -> bool {
    // SAFETY: only checks these format IDs. No clipboard lock or delayed rendering.
    unsafe { GetPriorityClipboardFormat(&FORMATS) > 0 }
}

pub(super) fn read() -> Result<Option<VirtualDrop>, PlatformError> {
    read_offers(
        |id| {
            // SAFETY: the format check does not open the clipboard.
            unsafe { IsClipboardFormatAvailable(id) }.is_ok()
        },
        read_bytes,
    )
}

pub(super) fn read_offers(
    offered: impl Fn(u32) -> bool,
    load: impl Fn(u32) -> Result<Option<Vec<u8>>, PlatformError>,
) -> Result<Option<VirtualDrop>, PlatformError> {
    let mut result = Ok(None);
    for id in FORMATS.iter().copied().filter(|&id| offered(id)) {
        // A broken or unavailable preferred representation needn't lose the screenshot.
        if let Some(bytes) = load(id)?
            && let Some((extension, bytes)) = file_bytes(id, bytes)
        {
            return Ok(Some(virtual_file(extension, bytes)));
        }
        result = Err(PlatformError::ClipboardMedia);
    }
    result
}

/// Hold the clipboard only for the copy, never while decoding or writing to disk.
fn read_bytes(id: u32) -> Result<Option<Vec<u8>>, PlatformError> {
    let _clipboard = OpenedClipboard::open(None)?;
    // SAFETY: the clipboard is open on this thread. It owns the returned handle.
    let Ok(handle) = (unsafe { GetClipboardData(id) }) else {
        return Ok(None);
    };
    // SAFETY: the clipboard stays open until the global memory has been copied and unlocked.
    unsafe { copy_media(HGLOBAL(handle.0)) }
}

/// # Safety
/// The memory must stay valid for the duration of the copy.
pub(super) unsafe fn copy_media(global: HGLOBAL) -> Result<Option<Vec<u8>>, PlatformError> {
    // SAFETY: every format in FORMATS stores a block of global memory.
    if unsafe { GlobalSize(global) } > MAX_BYTES {
        return Ok(None);
    }
    // SAFETY: the caller keeps the memory alive for this copy.
    unsafe { global_bytes(global, None) }
        .map(Some)
        .ok_or(PlatformError::ClipboardLock)
}

fn file_bytes(id: u32, mut bytes: Vec<u8>) -> Option<(&'static str, Vec<u8>)> {
    if id == u32::from(CF_DIB.0) || id == u32::from(CF_DIBV5.0) {
        return Some(("png", bitmap_png(bytes)?));
    }

    // GlobalSize can include allocator padding. Use the file's length or end marker where
    // possible, and never trust a clipboard format name alone to identify the contents.
    let extension = if bytes.starts_with(b"RIFF") {
        let length = u32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?) as usize + 8;
        if !(20..=bytes.len()).contains(&length) {
            return None;
        }
        bytes.truncate(length);
        match &bytes[8..12] {
            b"WAVE" => "wav",
            b"AVI " => "avi",
            b"WEBP" => "webp",
            _ => return None,
        }
    } else if bytes.get(4..8)? == b"ftyp" {
        let length = u32::from_be_bytes(bytes[..4].try_into().ok()?) as usize;
        if length < 16 || length + 8 > bytes.len() {
            return None;
        }
        "mp4"
    } else {
        let format = image::guess_format(&bytes).ok()?;
        ImageReader::with_format(Cursor::new(&bytes), format)
            .into_dimensions()
            .ok()?;
        match format {
            ImageFormat::Png => {
                trim_after(&mut bytes, b"\0\0\0\0IEND\xaeB\x60\x82")?;
                "png"
            }
            ImageFormat::Jpeg => {
                trim_after(&mut bytes, b"\xff\xd9")?;
                "jpg"
            }
            ImageFormat::Gif => {
                trim_after(&mut bytes, b"\x3b")?;
                "gif"
            }
            ImageFormat::Tiff => "tiff",
            ImageFormat::Bmp => {
                let length = u32::from_le_bytes(bytes.get(2..6)?.try_into().ok()?) as usize;
                if !(26..=bytes.len()).contains(&length) {
                    return None;
                }
                bytes.truncate(length);
                "bmp"
            }
            _ => return None,
        }
    };
    Some((extension, bytes))
}

fn bitmap_png(mut bytes: Vec<u8>) -> Option<Vec<u8>> {
    // Packed V4/V5 bitmaps with BI_BITFIELDS carry their four masks inside the header.
    // image 0.25 also skips three masks after it. Present the same masks as a V3 header
    // immediately before the pixels, without moving the pixel buffer.
    let header = u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?) as usize;
    let mut dib = bytes.as_mut_slice();
    if matches!(header, 108 | 124) && dib.get(16..20)? == 3_u32.to_le_bytes() {
        let start = header - 56;
        dib.get_mut(..header)?.copy_within(..56, start);
        dib = &mut dib[start..];
        dib[..4].copy_from_slice(&56_u32.to_le_bytes());
    }
    let decoder = BmpDecoder::new_without_file_header(Cursor::new(dib)).ok()?;
    if decoder.total_bytes() > MAX_BYTES as u64 {
        return None;
    }
    let image = DynamicImage::from_decoder(decoder).ok()?;
    drop(bytes);
    let mut png = Cursor::new(Vec::new());
    image.write_to(&mut png, ImageFormat::Png).ok()?;
    Some(png.into_inner())
}

fn trim_after(bytes: &mut Vec<u8>, marker: &[u8]) -> Option<()> {
    let end = bytes.windows(marker.len()).rposition(|s| s == marker)?;
    bytes.truncate(end + marker.len());
    Some(())
}

fn virtual_file(extension: &str, bytes: Vec<u8>) -> VirtualDrop {
    // SAFETY: reads the local clock into a SYSTEMTIME returned by value.
    let t = unsafe { GetLocalTime() };
    let name = format!(
        "{:04}-{:02}-{:02} {:02}{:02}{:02}-{:03}.{extension}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds
    );
    VirtualDrop {
        items: vec![Item {
            index: 0,
            parts: vec![name],
            is_dir: false,
            size: Some(bytes.len() as u64),
            created: None,
            accessed: None,
            written: None,
        }],
        format: 0, // Only a deferred source needs a FileContents format.
        source: Source::Fetched(vec![Some(Fetched::Bytes(bytes))]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Ole::CF_UNICODETEXT;

    // Two 24-bit BGR rows with one byte of padding each, bottom row first.
    fn dib() -> Vec<u8> {
        let mut bytes = vec![0; 40];
        bytes[0] = 40;
        bytes[4] = 1;
        bytes[8] = 2;
        bytes[12] = 1;
        bytes[14] = 24;
        bytes.extend_from_slice(&[255, 0, 0, 0, 0, 0, 255, 0]);
        bytes
    }

    #[test]
    fn broken_png_falls_back_to_the_bitmap() {
        let png = u32::from(registered(w!("PNG")));
        let bitmap = u32::from(CF_DIB.0);
        let drop = read_offers(
            |id| id == bitmap || id == png,
            |id| {
                Ok(Some(if id == png {
                    b"bad PNG".to_vec()
                } else {
                    dib()
                }))
            },
        )
        .unwrap()
        .unwrap();
        let (name, count) = drop.subject().unwrap();
        assert_eq!(count, 1);
        assert_eq!(std::path::Path::new(&name).extension().unwrap(), "png");
        assert!(arke_core::path::validate_file_name(&name).is_ok());
    }

    #[test]
    fn encoded_image_wins_over_bitmap_and_keeps_alpha_without_allocation_padding() {
        let png = u32::from(registered(w!("image/png")));
        let bitmap = u32::from(CF_DIBV5.0);
        let image = image::RgbaImage::from_pixel(1, 1, image::Rgba([20, 40, 80, 128]));
        let mut encoded = Cursor::new(Vec::new());
        image.write_to(&mut encoded, ImageFormat::Png).unwrap();
        let original = encoded.into_inner();
        let drop = read_offers(
            |id| id == png || id == bitmap,
            |id| {
                assert_eq!(id, png);
                let mut padded = original.clone();
                padded.extend_from_slice(&[0; 5]);
                Ok(Some(padded))
            },
        )
        .unwrap()
        .unwrap();
        let Source::Fetched(files) = drop.source else {
            panic!("the paste must own the clipboard bytes")
        };
        let [Some(Fetched::Bytes(bytes))] = files.as_slice() else {
            panic!("expected a single file")
        };
        assert_eq!(*bytes, original);
    }

    #[test]
    fn top_down_dibv5_preserves_the_alpha_mask() {
        let mut bytes = vec![0; 124];
        bytes[0] = 124;
        bytes[4] = 1;
        bytes[8..12].copy_from_slice(&(-1_i32).to_le_bytes());
        bytes[12] = 1;
        bytes[14] = 32;
        bytes[16] = 3; // BI_BITFIELDS
        for i in [42, 45, 48, 55] {
            bytes[i] = 255;
        }
        bytes.extend_from_slice(&[30, 20, 10, 128]);
        let (ext, png) = file_bytes(CF_DIBV5.0.into(), bytes).unwrap();
        assert_eq!(ext, "png");
        let pixels = image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!(pixels.as_raw(), &[10, 20, 30, 128]);
    }

    #[test]
    fn text_is_ignored_and_bad_or_oversized_bitmaps_are_rejected() {
        assert!(
            read_offers(|id| id == u32::from(CF_UNICODETEXT.0), |_| panic!())
                .unwrap()
                .is_none()
        );
        let bitmap = u32::from(CF_DIB.0);
        let mut huge = dib();
        huge[4..8].copy_from_slice(&30_000_i32.to_le_bytes());
        huge[8..12].copy_from_slice(&30_000_i32.to_le_bytes());
        for bytes in [huge, vec![], dib()[..42].to_vec()] {
            assert!(matches!(
                read_offers(|id| id == bitmap, |_| Ok(Some(bytes.clone()))),
                Err(PlatformError::ClipboardMedia)
            ));
        }
    }

    #[test]
    fn encoded_images_keep_their_original_bytes_and_extension() {
        let image = image::RgbImage::from_pixel(2, 2, image::Rgb([15, 30, 60]));
        for (name, format, extension) in [
            (w!("JFIF"), ImageFormat::Jpeg, "jpg"),
            (w!("GIF"), ImageFormat::Gif, "gif"),
            (w!("image/bmp"), ImageFormat::Bmp, "bmp"),
            (w!("image/webp"), ImageFormat::WebP, "webp"),
            (w!("image/tiff"), ImageFormat::Tiff, "tiff"),
        ] {
            let mut buffer = Cursor::new(Vec::new());
            image.write_to(&mut buffer, format).unwrap();
            let encoded = buffer.into_inner();
            let id = u32::from(registered(name));
            assert!(FORMATS.contains(&id));
            assert_eq!(file_bytes(id, encoded.clone()), Some((extension, encoded)));
        }
    }

    #[test]
    fn video_formats_require_a_container_header() {
        let mp4 = b"\0\0\0\x14ftypisom\0\0\0\0isom\0\0\0\x08mdat";
        let avi = b"RIFF\x10\0\0\0AVI LIST\x04\0\0\0hdrl";
        for (id, bytes, ext) in [
            (registered(w!("video/mp4")), mp4.as_slice(), "mp4"),
            (CF_RIFF.0, avi.as_slice(), "avi"),
        ] {
            assert_eq!(
                file_bytes(id.into(), bytes.to_vec()),
                Some((ext, bytes.to_vec()))
            );
            assert!(file_bytes(id.into(), bytes[..16].to_vec()).is_none());
        }
    }

    #[test]
    fn wave_paste_uses_the_declared_length_and_rejects_truncation() {
        let wave = b"RIFF\x26\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x40\x1f\0\0\x80\x3e\0\0\x02\0\x10\0data\x02\0\0\0\0\0";
        let id = u32::from(CF_WAVE.0);
        let mut padded = wave.to_vec();
        padded.extend_from_slice(&[0, 0]);
        let (ext, bytes) = file_bytes(id, padded).unwrap();
        assert_eq!(ext, "wav");
        assert_eq!(bytes, wave);
        assert!(file_bytes(id, wave[..44].to_vec()).is_none());
    }
}
