//! Remote media: streamed trailers, disk-cached pictures.

pub mod cache;
mod hls;
mod theatre;

pub use theatre::Theatre;
