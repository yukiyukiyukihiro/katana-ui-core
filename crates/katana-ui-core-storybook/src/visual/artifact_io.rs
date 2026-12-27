use image::codecs::gif::GifEncoder;
use image::{Delay, Frame, RgbaImage};
use std::fs::File;
use std::path::Path;

pub(super) const GIF_FRAME_DELAY_MS: u32 = 160;

pub(super) trait ArtifactPixels {
    fn width(&self) -> u32;
    fn height(&self) -> u32;
    fn rgba(&self) -> &[u8];
}

pub(super) fn write_png<P: ArtifactPixels>(pixels: &P, path: &Path) -> image::ImageResult<()> {
    image_for_pixels(pixels)?.save(path)
}

pub(super) fn write_gif<P: ArtifactPixels>(frames: &[P], path: &Path) -> image::ImageResult<()> {
    let file = File::create(path)?;
    let mut encoder = GifEncoder::new(file);
    let animation = frames
        .iter()
        .map(|pixels| {
            Ok(Frame::from_parts(
                image_for_pixels(pixels)?,
                0,
                0,
                Delay::from_numer_denom_ms(GIF_FRAME_DELAY_MS, 1),
            ))
        })
        .collect::<image::ImageResult<Vec<_>>>()?;
    encoder.encode_frames(animation)
}

pub(super) fn image_for_pixels<P: ArtifactPixels>(pixels: &P) -> image::ImageResult<RgbaImage> {
    RgbaImage::from_raw(pixels.width(), pixels.height(), pixels.rgba().to_vec()).ok_or_else(|| {
        image::ImageError::Parameter(image::error::ParameterError::from_kind(
            image::error::ParameterErrorKind::DimensionMismatch,
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{AnimationDecoder, ImageDecoder};
    use std::io::Cursor;

    #[derive(Clone)]
    struct FixturePixels {
        width: u32,
        height: u32,
        rgba: Vec<u8>,
    }

    impl ArtifactPixels for FixturePixels {
        fn width(&self) -> u32 {
            self.width
        }

        fn height(&self) -> u32 {
            self.height
        }

        fn rgba(&self) -> &[u8] {
            &self.rgba
        }
    }

    #[test]
    fn shared_encoder_preserves_png_and_gif_pixels_and_delay() -> Result<(), image::ImageError> {
        let frames = vec![
            FixturePixels {
                width: 2,
                height: 1,
                rgba: vec![255, 0, 0, 255, 0, 255, 0, 255],
            },
            FixturePixels {
                width: 2,
                height: 1,
                rgba: vec![0, 0, 255, 255, 255, 255, 0, 255],
            },
        ];
        let directory = tempfile::tempdir().map_err(image::ImageError::IoError)?;
        let png_path = directory.path().join("fixture.png");
        let gif_path = directory.path().join("fixture.gif");
        write_png(&frames[0], &png_path)?;
        write_gif(&frames, &gif_path)?;

        let png = image::open(&png_path)?.to_rgba8();
        assert_eq!(png.dimensions(), (2, 1));
        assert_eq!(png.as_raw(), &frames[0].rgba);

        let gif_bytes = std::fs::read(gif_path).map_err(image::ImageError::IoError)?;
        let decoder = image::codecs::gif::GifDecoder::new(Cursor::new(gif_bytes))?;
        assert_eq!(decoder.dimensions(), (2, 1));
        let decoded = decoder.into_frames().collect_frames()?;
        assert_eq!(decoded.len(), frames.len());
        for (decoded, expected) in decoded.iter().zip(frames.iter()) {
            assert_eq!(decoded.buffer().as_raw(), &expected.rgba);
            assert_eq!(decoded.delay().numer_denom_ms(), (GIF_FRAME_DELAY_MS, 1));
        }
        Ok(())
    }

    #[test]
    fn shared_encoder_rejects_mismatched_rgba_dimensions() -> Result<(), std::io::Error> {
        let pixels = FixturePixels {
            width: 2,
            height: 2,
            rgba: vec![255],
        };
        assert!(image_for_pixels(&pixels).is_err());
        let root = tempfile::tempdir()?;
        let gif = root.path().join("invalid.gif");
        assert!(matches!(
            write_gif(&[pixels], &gif),
            Err(image::ImageError::Parameter(_))
        ));
        assert_eq!(std::fs::metadata(gif)?.len(), 0);
        Ok(())
    }
}
