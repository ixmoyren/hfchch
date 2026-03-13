mod progress;
/// The asynchronous version of the API
#[cfg(feature = "tokio")]
pub mod tokio;

const HF_ENDPOINT: &str = "HF_ENDPOINT";
