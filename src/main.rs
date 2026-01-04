use std::{env, path::PathBuf};

use anyhow::{bail, Context, Result};
use opencv::{
    core::{self, Mat, Point, Rect, Scalar},
    imgcodecs,
    imgproc,
    prelude::*,
};
use screenshots::Screen;

fn main() {
    if let Err(err) = ensure_runtime_paths().and_then(|_| run()) {
        eprintln!("{err:?}");
        std::process::exit(1);
    }
}

fn ensure_runtime_paths() -> Result<()> {
    const OPENCV_BIN: &str = "E:/software/opencv/opencv/build/x64/vc16/bin";

    let bin_path = PathBuf::from(OPENCV_BIN);
    if !bin_path.exists() {
        bail!("Configured OpenCV bin path {OPENCV_BIN} does not exist");
    }

    let current = env::var_os("PATH").unwrap_or_default();
    let mut paths: Vec<_> = env::split_paths(&current).collect();
    if !paths.iter().any(|p| p == &bin_path) {
        paths.insert(0, bin_path);
        let new_path = env::join_paths(paths).context("Failed to rebuild PATH")?;
        unsafe {
            env::set_var("PATH", &new_path);
        }
    }

    Ok(())
}

fn run() -> Result<()> {
    let config = Config::from_env()?;
    let mut screen_bgr = capture_primary_screen_bgr()?;
    let template = load_template(&config.template_path)?;

    if template.cols() > screen_bgr.cols() || template.rows() > screen_bgr.rows() {
        bail!("Template image is larger than the captured screen");
    }

    if let Some((rect, score)) = find_template(&screen_bgr, &template, config.threshold)? {
        println!(
            "Matched template at ({}, {}) with score {:.3}",
            rect.x, rect.y, score
        );

        if let Some(output_path) = &config.annotated_output {
            draw_match(&mut screen_bgr, rect)?;
            imgcodecs::imwrite(
                output_path.to_string_lossy().as_ref(),
                &screen_bgr,
                &core::Vector::<i32>::new(),
            )
            .with_context(|| format!("Failed to save annotated image to {output_path:?}"))?;
            println!("Annotated screenshot saved to {}", output_path.display());
        }
    } else {
        println!(
            "Template not found with threshold {:.2}. Try lowering the threshold or using a sharper template.",
            config.threshold
        );
    }

    Ok(())
}

fn draw_match(image: &mut Mat, rect: Rect) -> Result<()> {
    imgproc::rectangle(
        image,
        rect,
        Scalar::new(0.0, 255.0, 255.0, 0.0),
        2,
        imgproc::LINE_8,
        0,
    )?;
    Ok(())
}

fn find_template(screen: &Mat, template: &Mat, threshold: f32) -> Result<Option<(Rect, f32)>> {
    let result_cols = screen.cols() - template.cols() + 1;
    let result_rows = screen.rows() - template.rows() + 1;

    if result_cols <= 0 || result_rows <= 0 {
        return Ok(None);
    }

    let mut result = Mat::new_rows_cols_with_default(
        result_rows,
        result_cols,
        core::CV_32FC1,
        Scalar::all(0.0),
    )?;

    imgproc::match_template(
        screen,
        template,
        &mut result,
        imgproc::TM_CCOEFF_NORMED,
        &Mat::default(),
    )?;

    let mut min_val = 0.0;
    let mut max_val = 0.0;
    let mut min_loc = Point::default();
    let mut max_loc = Point::default();

    core::min_max_loc(
        &result,
        Some(&mut min_val),
        Some(&mut max_val),
        Some(&mut min_loc),
        Some(&mut max_loc),
        &Mat::default(),
    )?;

    let score = max_val as f32;
    if score >= threshold {
        let rect = Rect::new(
            max_loc.x,
            max_loc.y,
            template.cols().max(1),
            template.rows().max(1),
        );
        Ok(Some((rect, score)))
    } else {
        Ok(None)
    }
}

fn load_template(path: &PathBuf) -> Result<Mat> {
    let template = imgcodecs::imread(path.to_string_lossy().as_ref(), imgcodecs::IMREAD_COLOR)
        .with_context(|| format!("Failed to read template image from {path:?}"))?;
    if template.empty() {
        bail!("Template image at {path:?} is empty");
    }
    Ok(template)
}

fn capture_primary_screen_bgr() -> Result<Mat> {
    let screen = Screen::all()
        .context("Unable to enumerate displays")?
        .into_iter()
        .next()
        .context("No displays detected")?;

    let image = screen.capture().context("Failed to capture screen")?;
    let width = image.width() as i32;
    let height = image.height() as i32;
    let rgba = image.as_raw();

    let mut bgr_buf = Vec::with_capacity((width as usize) * (height as usize) * 3);
    for px in rgba.chunks_exact(4) {
        bgr_buf.push(px[2]);
        bgr_buf.push(px[1]);
        bgr_buf.push(px[0]);
    }

    let mut bgr =
        Mat::new_rows_cols_with_default(height, width, core::CV_8UC3, Scalar::all(0.0))?;
    bgr.data_bytes_mut()?.copy_from_slice(&bgr_buf);
    Ok(bgr)
}

struct Config {
    template_path: PathBuf,
    threshold: f32,
    annotated_output: Option<PathBuf>,
}

impl Config {
    fn from_env() -> Result<Self> {
        let mut args = env::args().skip(1);
        let template_path = args
            .next()
            .map(PathBuf::from)
            .context("Usage: opencv-rs-demo <template_path> [threshold] [annotated_output]")?;

        let threshold = if let Some(arg) = args.next() {
            arg.parse::<f32>()
                .context("Threshold must be a floating point number between 0 and 1")?
        } else {
            0.85
        };

        if !(0.0..=1.0).contains(&threshold) {
            bail!("Threshold must be within [0, 1]");
        }

        let annotated_output = args.next().map(PathBuf::from);

        Ok(Self {
            template_path,
            threshold,
            annotated_output,
        })
    }
}
