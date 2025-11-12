// Geometry module - Pure math and coordinate operations
//
// This module is completely platform-agnostic and contains no map-specific code.

mod distance;
pub mod geojson;
mod point;

pub use distance::{euclidean_distance, format_distance, haversine_distance, Distance};
pub use point::LatLng;
