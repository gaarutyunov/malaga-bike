// Search module - Geocoding and coordinate validation

pub mod geocoding;
pub mod validation;

pub use geocoding::{utm_to_wgs84, wgs84_to_utm};
pub use validation::validate_coordinates;
