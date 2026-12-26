#[path = "story_comparison_encoder/compare.rs"]
mod compare;
use compare::{compare_gif, compare_png_frames};
#[path = "../src/visual/artifact_io.rs"]
mod artifact_io;
#[path = "../src/system/process_service.rs"]
mod system;
#[cfg(test)]
#[path = "story_comparison_encoder/tests.rs"]
mod tests;
use image::RgbaImage;
use std::env;
use std::time::Instant;
type NamedImage = (String, RgbaImage);
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

const MIN_FRAME_NAME_LENGTH: usize = 7;

struct Options {
    input: PathBuf,
    output: PathBuf,
    gif_name: String,
    compare: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1).peekable();
    if args.peek().is_some_and(|arg| arg == "--delegate") {
        args.next();
        let status = crate::system::ProcessService::create_command(env::current_exe()?)
            .args(args)
            .status()?;
        return status
            .success()
            .then_some(())
            .ok_or_else(|| "conversion failed".into());
    }
    run(parse_options(args)?)
}

fn run(options: Options) -> Result<(), Box<dyn Error>> {
    let frames = read_png_frames(&options.input)?;
    if frames.is_empty() {
        return Err("no frames".into());
    }
    let started = Instant::now();
    write_reencoded_artifacts(&options, &frames)?;
    println!("encode_seconds={}", started.elapsed().as_secs_f64());
    if options.compare {
        compare_png_frames(&options.input, &options.output, &frames)?;
        compare_gif(
            &options.input.join(&options.gif_name),
            &options.output.join(&options.gif_name),
            &frames,
        )?;
        println!("story-comparison: PASS frames={}", frames.len());
    }
    Ok(())
}

fn parse_options<I>(mut args: I) -> Result<Options, Box<dyn Error>>
where
    I: Iterator<Item = String>,
{
    let mut input = None;
    let mut output = None;
    let mut gif_name = None;
    let mut compare = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--input" => input = Some(PathBuf::from(args.next().ok_or("missing --input value")?)),
            "--output" => {
                output = Some(PathBuf::from(args.next().ok_or("missing --output value")?))
            }
            "--gif" => gif_name = Some(args.next().ok_or("missing --gif value")?),
            "--compare" => compare = true,
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    let gif_name = gif_name.ok_or("missing --gif")?;
    if Path::new(&gif_name).file_name() != Some(gif_name.as_ref()) {
        return Err("expected gif basename".into());
    }
    Ok(Options {
        input: input.ok_or("missing --input")?,
        output: output.ok_or("missing --output")?,
        gif_name,
        compare,
    })
}

fn read_png_frames(input: &Path) -> Result<Vec<NamedImage>, Box<dyn Error>> {
    let mut paths = fs::read_dir(input)?
        .map(|entry| entry.map(|item| item.path()))
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    paths
        .into_iter()
        .filter(|path| is_frame_png(path))
        .map(|path| {
            let name = path
                .file_name()
                .and_then(|value| value.to_str())
                .ok_or("frame name is not UTF-8")?
                .to_owned();
            Ok((name, image::open(path)?.to_rgba8()))
        })
        .collect()
}

fn is_frame_png(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };
    let bytes = name.as_bytes();
    bytes.len() >= MIN_FRAME_NAME_LENGTH
        && bytes[0].is_ascii_digit()
        && bytes[1].is_ascii_digit()
        && bytes[2] == b'-'
        && path.extension().is_some_and(|extension| extension == "png")
}

impl artifact_io::ArtifactPixels for (String, RgbaImage) {
    fn width(&self) -> u32 {
        self.1.width()
    }
    fn height(&self) -> u32 {
        self.1.height()
    }
    fn rgba(&self) -> &[u8] {
        self.1.as_raw()
    }
}

fn write_reencoded_artifacts(
    options: &Options,
    frames: &[(String, RgbaImage)],
) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(&options.output)?;
    for frame in frames {
        artifact_io::write_png(frame, &options.output.join(&frame.0))?;
    }
    artifact_io::write_gif(frames, &options.output.join(&options.gif_name))?;
    for entry in fs::read_dir(&options.input)? {
        let path = entry?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            let name = path
                .file_name()
                .ok_or("manifest name is missing")?
                .to_owned();
            fs::copy(path, options.output.join(name))?;
        }
    }
    Ok(())
}
