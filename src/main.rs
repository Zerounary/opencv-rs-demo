use std::{env, path::Path, path::PathBuf};

use opencv::prelude::MatTraitConst;
use opencv_rs_demo::{
    runtime,
    template_match::{draw_match, find_template, load_template, save_bgr_image},
    Error, Result,
};

#[cfg(feature = "screen")]
use opencv_rs_demo::screen_capture;

fn main() {
    if let Err(err) = ensure_runtime_paths().and_then(|_| run()) {
        eprintln!("{err:?}");
        std::process::exit(1);
    }
}

fn ensure_runtime_paths() -> Result<()> {
    const OPENCV_BIN: &str = "E:/software/opencv/opencv/build/x64/vc16/bin";

    runtime::ensure_runtime_paths(OPENCV_BIN)
}

fn run() -> Result<()> {
    let config = Config::from_env()?;

    let template = load_template(&config.template_path)?;

    #[cfg(not(feature = "screen"))]
    {
        let _ = template;
        return Err(Error::msg("This binary requires the `screen` feature"));
    }

    #[cfg(feature = "screen")]
    {
        let captured = screen_capture::capture_all_screens_bgr()?;
        if captured.is_empty() {
            return Err(Error::msg("No displays detected"));
        }

        let total = captured.len();

        let mut any_match = false;
        for item in captured {
            let mut screen_bgr = item.bgr;
            if template.cols() > screen_bgr.cols() || template.rows() > screen_bgr.rows() {
                println!(
                    "Skipping screen #{} ({}x{}): template is larger than this screen.",
                    item.index + 1,
                    screen_bgr.cols(),
                    screen_bgr.rows()
                );
                continue;
            }

            if let Some((rect, score)) = find_template(&screen_bgr, &template, config.threshold)? {
                any_match = true;
                let global_x = rect.x + item.screen.display_info.x;
                let global_y = rect.y + item.screen.display_info.y;
                println!(
                    "Matched template on screen #{} (id={}) at local ({}, {}) / global ({}, {}) with score {:.3}",
                    item.index + 1,
                    item.screen.display_info.id,
                    rect.x,
                    rect.y,
                    global_x,
                    global_y,
                    score
                );

                if let Some(base_path) = &config.annotated_output {
                    draw_match(&mut screen_bgr, rect)?;
                    let output_path = annotated_output_path(base_path, item.index, total);
                    save_bgr_image(&output_path, &screen_bgr)?;
                    println!(
                        "Annotated screenshot for screen #{} saved to {}",
                        item.index + 1,
                        output_path.display()
                    );
                }
            } else {
                println!(
                    "Template not found on screen #{} (threshold {:.2}). Try lowering the threshold or using a sharper template.",
                    item.index + 1,
                    config.threshold
                );
            }
        }

        if !any_match {
            println!(
                "Template not found on any screen with threshold {:.2}.",
                config.threshold
            );
        }

        Ok(())
    }
}

fn annotated_output_path(base: &PathBuf, idx: usize, total: usize) -> PathBuf {
    if total <= 1 {
        return base.clone();
    }

    let stem = base
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("annotated");
    let ext = base.extension().and_then(|s| s.to_str()).unwrap_or("png");
    let parent = base.parent().filter(|p| !p.as_os_str().is_empty());

    let file_name = format!("{stem}_screen{}.{}", idx + 1, ext);
    let output = if let Some(parent) = parent {
        parent.join(file_name)
    } else {
        Path::new(&file_name).to_path_buf()
    };

    output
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
            .ok_or_else(|| Error::msg("Usage: opencv-rs-demo <template_path> [threshold] [annotated_output]"))?;

        let threshold = if let Some(arg) = args.next() {
            arg.parse::<f32>().map_err(|_| {
                Error::msg("Threshold must be a floating point number between 0 and 1")
            })?
        } else {
            0.85
        };

        if !(0.0..=1.0).contains(&threshold) {
            return Err(Error::msg("Threshold must be within [0, 1]"));
        }

        let annotated_output = args.next().map(PathBuf::from);

        Ok(Self {
            template_path,
            threshold,
            annotated_output,
        })
    }
}
