// Coordinate validation

use crate::geometry::LatLng;

/// Validate that coordinates are within valid ranges
///
/// # Arguments
/// * `lng` - Longitude (-180 to 180)
/// * `lat` - Latitude (-90 to 90)
///
/// # Returns
/// `true` if coordinates are valid, `false` otherwise
pub fn validate_coordinates(lng: f64, lat: f64) -> bool {
    (-90.0..=90.0).contains(&lat)
        && (-180.0..=180.0).contains(&lng)
        && lat.is_finite()
        && lng.is_finite()
}

/// Validate a LatLng point
pub fn validate_latlng(point: &LatLng) -> bool {
    validate_coordinates(point.lng, point.lat)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_coordinates_valid() {
        assert!(validate_coordinates(0.0, 0.0));
        assert!(validate_coordinates(-4.4214, 36.7213));
        assert!(validate_coordinates(180.0, 90.0));
        assert!(validate_coordinates(-180.0, -90.0));
    }

    #[test]
    fn test_validate_coordinates_invalid() {
        assert!(!validate_coordinates(0.0, 91.0)); // Lat too high
        assert!(!validate_coordinates(0.0, -91.0)); // Lat too low
        assert!(!validate_coordinates(181.0, 0.0)); // Lng too high
        assert!(!validate_coordinates(-181.0, 0.0)); // Lng too low
        assert!(!validate_coordinates(f64::NAN, 0.0)); // NaN
        assert!(!validate_coordinates(0.0, f64::INFINITY)); // Infinity
    }

    #[test]
    fn test_validate_latlng() {
        assert!(validate_latlng(&LatLng::new(36.7213, -4.4214)));
        assert!(!validate_latlng(&LatLng::new(91.0, 0.0)));
    }
}
