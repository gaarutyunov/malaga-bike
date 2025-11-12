// Coordinate transformations (UTM <-> WGS84)
//
// Note: For production use, consider using a proper coordinate transformation library.
// This implementation provides basic UTM Zone 30N transformations for Málaga.

use crate::geometry::LatLng;

/// Convert UTM Zone 30N coordinates to WGS84
///
/// This is a simplified transformation for the Málaga area (UTM Zone 30N, EPSG:25830).
/// For production use, consider using a proper projection library like proj4.
///
/// # Arguments
/// * `utm_x` - Easting in meters
/// * `utm_y` - Northing in meters
///
/// # Returns
/// WGS84 coordinates (lat, lng)
pub fn utm_to_wgs84(utm_x: f64, utm_y: f64) -> LatLng {
    // Note: This is a placeholder. In production, use a proper library like proj4-rs
    // For now, we'll use an approximate conversion that works for Málaga

    // Málaga is in UTM Zone 30N
    // These are approximate conversion constants
    const FALSE_EASTING: f64 = 500000.0;
    const SCALE_FACTOR: f64 = 0.9996;
    const EQUATORIAL_RADIUS: f64 = 6378137.0;

    let x = utm_x - FALSE_EASTING;
    let y = utm_y;

    // Simplified inverse projection (approximate)
    let lng_origin = -3.0; // Central meridian for UTM Zone 30N

    // Very rough approximation - in production use proj4
    let lat = y / (EQUATORIAL_RADIUS * SCALE_FACTOR) * (180.0 / std::f64::consts::PI);
    let lng =
        lng_origin + (x / (EQUATORIAL_RADIUS * SCALE_FACTOR)) * (180.0 / std::f64::consts::PI);

    LatLng::new(lat, lng)
}

/// Convert WGS84 coordinates to UTM Zone 30N
///
/// This is a simplified transformation for the Málaga area.
///
/// # Arguments
/// * `point` - WGS84 coordinates
///
/// # Returns
/// (utm_x, utm_y) in meters
pub fn wgs84_to_utm(point: &LatLng) -> (f64, f64) {
    // Note: This is a placeholder. In production, use a proper library like proj4-rs

    const FALSE_EASTING: f64 = 500000.0;
    const SCALE_FACTOR: f64 = 0.9996;
    const EQUATORIAL_RADIUS: f64 = 6378137.0;

    let lng_origin = -3.0; // Central meridian for UTM Zone 30N

    // Very rough approximation - in production use proj4
    let x = (point.lng - lng_origin)
        * (std::f64::consts::PI / 180.0)
        * EQUATORIAL_RADIUS
        * SCALE_FACTOR
        + FALSE_EASTING;
    let y = point.lat * (std::f64::consts::PI / 180.0) * EQUATORIAL_RADIUS * SCALE_FACTOR;

    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_utm_to_wgs84_approximate() {
        // These tests use very approximate values since we're using a simplified transformation
        let (utm_x, utm_y) = (372000.0, 4065000.0); // Approximate Málaga city center in UTM
        let point = utm_to_wgs84(utm_x, utm_y);

        // Should be roughly in Málaga area
        assert!(point.lat > 36.0 && point.lat < 37.0);
        assert!(point.lng > -5.0 && point.lng < -4.0);
    }

    #[test]
    fn test_coordinate_conversion_roundtrip() {
        let original = LatLng::new(36.7213, -4.4214);
        let (utm_x, utm_y) = wgs84_to_utm(&original);
        let converted = utm_to_wgs84(utm_x, utm_y);

        // Due to approximation, we allow larger error margins
        assert!((original.lat - converted.lat).abs() < 0.1);
        assert!((original.lng - converted.lng).abs() < 0.1);
    }
}
