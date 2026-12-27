use image::AnimationDecoder;
use image::RgbaImage;
use std::error::Error;
use std::fs::File;
use std::path::Path;
const FRAME_DELAY_MS: u32 = 160;
type DecodedFrame = (RgbaImage, (u32, u32));
use image::codecs::gif::GifDecoder;
use std::io::BufReader;
pub(super) fn compare_png_frames(
    input: &Path,
    output: &Path,
    frames: &[(String, RgbaImage)],
) -> Result<(), Box<dyn Error>> {
    for (name, expected) in frames {
        let actual = image::open(output.join(name))?.to_rgba8();
        if actual.dimensions() != expected.dimensions() || actual.as_raw() != expected.as_raw() {
            return Err(format!("PNG pixels differ: {}", input.join(name).display()).into());
        }
    }
    Ok(())
}

pub(super) fn compare_gif(
    expected_path: &Path,
    actual_path: &Path,
    expected_frames: &[(String, RgbaImage)],
) -> Result<(), Box<dyn Error>> {
    let expected = decode_gif(expected_path)?;
    let actual = decode_gif(actual_path)?;
    if expected.len() != actual.len() || expected.len() != expected_frames.len() {
        return Err("GIF frame count differs".into());
    }
    for ((expected_image, expected_delay), (actual_image, actual_delay)) in
        expected.iter().zip(actual.iter())
    {
        if expected_image.as_raw() != actual_image.as_raw()
            || expected_image.dimensions() != actual_image.dimensions()
            || actual_delay != &(FRAME_DELAY_MS, 1)
            || expected_delay != &(FRAME_DELAY_MS, 1)
        {
            return Err("GIF pixels, order, dimensions, or delay differ".into());
        }
    }
    Ok(())
}

fn decode_gif(path: &Path) -> Result<Vec<DecodedFrame>, Box<dyn Error>> {
    let decoder = GifDecoder::new(BufReader::new(File::open(path)?))?;
    Ok(decoder
        .into_frames()
        .collect_frames()?
        .into_iter()
        .map(|frame| {
            let delay = frame.delay().numer_denom_ms();
            (frame.into_buffer(), delay)
        })
        .collect())
}
