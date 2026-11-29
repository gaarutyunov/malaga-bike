// Distance calculations
//
// Pure functions for calculating distances between coordinates.
// All functions are platform-agnostic.

use super::LatLng;

/// Earth's radius in meters
const EARTH_RADIUS_M: f64 = 6371000.0;

/// Distance in meters
pub type Distance = f64;

/// Calculate distance between two points using the Haversine formula
///
/// This is the most accurate method for calculating distances on Earth's surface.
/// Returns distance in meters.
///
/// # Arguments
/// * `coord1` - First coordinate
/// * `coord2` - Second coordinate
///
/// # Example
/// ```
/// use malaga_bike::geometry::{LatLng, haversine_distance};
///
/// let malaga = LatLng::new(36.7213, -4.4214);
/// let cathedral = LatLng::new(36.7201, -4.4183);
/// let distance = haversine_distance(&malaga, &cathedral);
/// assert!(distance > 250.0 && distance < 350.0); // Approximately 300 meters
/// ```
pub fn haversine_distance(coord1: &LatLng, coord2: &LatLng) -> Distance {
    let lat1_rad = coord1.lat.to_radians();
    let lat2_rad = coord2.lat.to_radians();
    let delta_lat = (coord2.lat - coord1.lat).to_radians();
    let delta_lng = (coord2.lng - coord1.lng).to_radians();

    let a = (delta_lat / 2.0).sin().powi(2)
        + lat1_rad.cos() * lat2_rad.cos() * (delta_lng / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

    EARTH_RADIUS_M * c
}

/// Calculate Euclidean distance between two points
///
/// This is a simple straight-line distance calculation, useful for finding
/// nearby vertices in a graph. Less accurate for geographic distances.
/// Returns distance in coordinate units (not meters).
///
/// # Arguments
/// * `coord1` - First coordinate
/// * `coord2` - Second coordinate
pub fn euclidean_distance(coord1: &LatLng, coord2: &LatLng) -> f64 {
    let dx = coord2.lng - coord1.lng;
    let dy = coord2.lat - coord1.lat;
    (dx * dx + dy * dy).sqrt()
}

/// Format distance for display
///
/// Returns a human-readable string with appropriate units:
/// - Distances >= 1000m are shown in km (e.g., "1.25 km")
/// - Distances < 1000m are shown in m (e.g., "850 m")
///
/// # Arguments
/// * `meters` - Distance in meters
///
/// # Example
/// ```
/// use malaga_bike::geometry::format_distance;
///
/// assert_eq!(format_distance(500.0), "500 m");
/// assert_eq!(format_distance(1500.0), "1.50 km");
/// ```
pub fn format_distance(meters: Distance) -> String {
    if meters >= 1000.0 {
        format!("{:.2} km", meters / 1000.0)
    } else {
        format!("{:.0} m", meters)
    }
}

/// Calculate bearing between two points
///
/// Returns bearing in degrees (0-360) where:
/// - 0 is north
/// - 90 is east
/// - 180 is south
/// - 270 is west
///
/// # Arguments
/// * `from` - Starting point
/// * `to` - Destination point
pub fn calculate_bearing(from: &LatLng, to: &LatLng) -> f64 {
    let from_lat = from.lat.to_radians();
    let from_lng = from.lng.to_radians();
    let to_lat = to.lat.to_radians();
    let to_lng = to.lng.to_radians();

    let d_lng = to_lng - from_lng;

    let y = d_lng.sin() * to_lat.cos();
    let x = from_lat.cos() * to_lat.sin() - from_lat.sin() * to_lat.cos() * d_lng.cos();

    let bearing = y.atan2(x).to_degrees();

    // Normalize to 0-360
    (bearing + 360.0) % 360.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_haversine_same_point() {
        let point = LatLng::new(36.7213, -4.4214);
        let distance = haversine_distance(&point, &point);
        assert!(distance < 0.01, "Distance should be near zero");
    }

    #[test]
    fn test_haversine_known_distance() {
        // Málaga Plaza to Cathedral (~300m)
        let plaza = LatLng::new(36.7213, -4.4214);
        let cathedral = LatLng::new(36.7201, -4.4183);
        let distance = haversine_distance(&plaza, &cathedral);
        assert!(distance > 250.0 && distance < 350.0);
    }

    #[test]
    fn test_haversine_symmetry() {
        let point_a = LatLng::new(36.7213, -4.4214);
        let point_b = LatLng::new(36.7201, -4.4183);
        let dist_ab = haversine_distance(&point_a, &point_b);
        let dist_ba = haversine_distance(&point_b, &point_a);
        assert!((dist_ab - dist_ba).abs() < 0.001);
    }

    #[test]
    fn test_euclidean_distance() {
        let point_a = LatLng::new(0.0, 0.0);
        let point_b = LatLng::new(3.0, 4.0);
        let distance = euclidean_distance(&point_a, &point_b);
        assert!((distance - 5.0).abs() < 0.001); // 3-4-5 triangle
    }

    #[test]
    fn test_format_distance_meters() {
        assert_eq!(format_distance(500.0), "500 m");
        assert_eq!(format_distance(999.0), "999 m");
    }

    #[test]
    fn test_format_distance_kilometers() {
        assert_eq!(format_distance(1000.0), "1.00 km");
        assert_eq!(format_distance(1500.0), "1.50 km");
        assert_eq!(format_distance(12345.0), "12.35 km");
    }

    #[test]
    fn test_calculate_bearing_north() {
        let from = LatLng::new(36.0, -4.0);
        let to = LatLng::new(37.0, -4.0); // Due north
        let bearing = calculate_bearing(&from, &to);
        assert!((bearing - 0.0).abs() < 1.0); // Should be close to 0 (north)
    }

    #[test]
    fn test_calculate_bearing_east() {
        let from = LatLng::new(36.0, -4.0);
        let to = LatLng::new(36.0, -3.0); // Due east
        let bearing = calculate_bearing(&from, &to);
        assert!((bearing - 90.0).abs() < 1.0); // Should be close to 90 (east)
    }

    #[test]
    fn test_calculate_bearing_range() {
        let from = LatLng::new(36.7213, -4.4214);
        let to = LatLng::new(36.7201, -4.4183);
        let bearing = calculate_bearing(&from, &to);
        assert!((0.0..360.0).contains(&bearing));
    }
}
