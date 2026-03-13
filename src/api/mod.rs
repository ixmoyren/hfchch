mod file_ext;
mod progress;
/// The asynchronous version of the API
#[cfg(feature = "tokio")]
pub mod tokio;

pub use progress::*;

const HF_ENDPOINT: &str = "HF_ENDPOINT";
