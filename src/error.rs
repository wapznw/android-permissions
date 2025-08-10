use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Library not initialized or JNI environment unavailable")]
    NotInitialized,

    #[error("JNI call failed: {0}")]
    Jni(#[from] jni::errors::Error),

    #[error("Java class not found in JNI: {0}")]
    ClassNotFound(String),

    #[error("Callback channel for permission request has been dropped, possibly because the app was closed before receiving the result")]
    CallbackChannelDropped,

    #[error("IO error: {0}")]
    Io(std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;