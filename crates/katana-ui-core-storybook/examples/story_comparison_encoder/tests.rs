use super::*;

#[test]
fn process_rejects_missing_frames_or_paths() -> Result<(), Box<dyn Error>> {
    let root = tempfile::tempdir()?;
    let input = root.path().join("input");
    let output = root.path().join("output");
    fs::create_dir(&input)?;
    let options = || {
        parse_options(
            [
                "--input".to_string(),
                input.display().to_string(),
                "--output".to_string(),
                output.display().to_string(),
                "--gif".to_string(),
                "motion.gif".to_string(),
                "--compare".to_string(),
            ]
            .into_iter(),
        )
    };
    assert!(run(options()?).is_err());
    assert!(!output.exists());
    for flag in ["--invalid", "--input", "--output", "--gif"] {
        assert!(parse_options([flag.to_string()].into_iter()).is_err());
    }
    assert!(parse_options(["--gif".into(), "../file.gif".into()].into_iter()).is_err());
    let name = "00-frame.png";
    let original = RgbaImage::from_pixel(2, 1, image::Rgba([255, 0, 0, 255]));
    original.save(input.join(name))?;
    fs::write(input.join("manifest.json"), b"{}")?;
    let frames = read_png_frames(&input)?;
    let gif = input.join("motion.gif");
    artifact_io::write_gif(&frames, &gif)?;
    run(options()?)?;
    assert_eq!(fs::read(output.join("manifest.json"))?, b"{}");
    let other = vec![(name.into(), RgbaImage::new(1, 1))];
    assert!(compare_png_frames(&input, &output, &other).is_err());
    let other_gif = output.join("motion.gif");
    assert!(compare_gif(&gif, &other_gif, &[]).is_err());
    artifact_io::write_gif(&other, &other_gif)?;
    assert!(compare_gif(&gif, &other_gif, &frames).is_err());
    Ok(())
}
