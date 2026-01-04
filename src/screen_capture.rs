use opencv::{
    core::{self, Mat, Scalar},
    prelude::MatTraitManual,
};
use screenshots::Screen;

use crate::{Error, Result};

pub struct CapturedScreen {
    pub index: usize,
    pub screen: Screen,
    pub bgr: Mat,
}

pub fn capture_all_screens_bgr() -> Result<Vec<CapturedScreen>> {
    let screens = Screen::all().map_err(|e| Error::msg(e.to_string()))?;
    let mut out = Vec::with_capacity(screens.len());

    for (index, screen) in screens.into_iter().enumerate() {
        let bgr = capture_screen_bgr(&screen)?;
        out.push(CapturedScreen { index, screen, bgr });
    }

    Ok(out)
}

pub fn capture_screen_bgr(screen: &Screen) -> Result<Mat> {
    let image = screen
        .capture()
        .map_err(|e| Error::msg(format!("Failed to capture screen: {e}")))?;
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
