use std::{env, path::PathBuf};

use crate::{Error, Result};

pub fn ensure_runtime_paths(opencv_bin: &str) -> Result<()> {
    let bin_path = PathBuf::from(opencv_bin);
    if !bin_path.exists() {
        return Err(Error::msg(format!(
            "Configured OpenCV bin path {opencv_bin} does not exist"
        )));
    }

    let current = env::var_os("PATH").unwrap_or_default();
    let mut paths: Vec<_> = env::split_paths(&current).collect();
    if !paths.iter().any(|p| p == &bin_path) {
        paths.insert(0, bin_path);
        let new_path = env::join_paths(paths)
            .map_err(|_| Error::msg("Failed to rebuild PATH"))?;
        unsafe {
            env::set_var("PATH", &new_path);
        }
    }

    Ok(())
}
