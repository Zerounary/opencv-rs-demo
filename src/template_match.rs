use std::path::Path;

use opencv::{
    core::{self, Mat, Point, Rect, Scalar},
    imgcodecs,
    imgproc,
    prelude::*,
};

use crate::{Error, Result};

pub fn load_template(path: &Path) -> Result<Mat> {
    let path_str = path
        .to_str()
        .ok_or_else(|| Error::msg("Template path is not valid UTF-8"))?;

    let template = imgcodecs::imread(path_str, imgcodecs::IMREAD_COLOR)?;
    if template.empty() {
        return Err(Error::msg(format!(
            "Template image at {} is empty",
            path.display()
        )));
    }
    Ok(template)
}

pub fn draw_match(image: &mut Mat, rect: Rect) -> Result<()> {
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

pub fn find_template(screen: &Mat, template: &Mat, threshold: f32) -> Result<Option<(Rect, f32)>> {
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
        let rect = Rect::new(max_loc.x, max_loc.y, template.cols().max(1), template.rows().max(1));
        Ok(Some((rect, score)))
    } else {
        Ok(None)
    }
}

pub fn save_bgr_image(path: &Path, image: &Mat) -> Result<()> {
    let path_str = path
        .to_str()
        .ok_or_else(|| Error::msg("Output path is not valid UTF-8"))?;

    imgcodecs::imwrite(path_str, image, &core::Vector::<i32>::new())?;
    Ok(())
}
