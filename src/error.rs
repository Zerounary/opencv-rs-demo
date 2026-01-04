use std::{error::Error as StdError, fmt, io};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Msg(String),
    OpenCv(opencv::Error),
    Io(io::Error),
}

impl Error {
    pub fn msg(msg: impl Into<String>) -> Self {
        Self::Msg(msg.into())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Msg(msg) => write!(f, "{msg}"),
            Self::OpenCv(err) => write!(f, "OpenCV error: {err}"),
            Self::Io(err) => write!(f, "IO error: {err}"),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::Msg(_) => None,
            Self::OpenCv(err) => Some(err),
            Self::Io(err) => Some(err),
        }
    }
}

impl From<opencv::Error> for Error {
    fn from(value: opencv::Error) -> Self {
        Self::OpenCv(value)
    }
}

impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}
