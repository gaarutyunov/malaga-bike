// Geographic points and coordinate operations

use serde::{Deserialize, Serialize};

/// A geographic coordinate (latitude, longitude)
///
/// This is the core type for representing locations on Earth.
/// Coordinates use the WGS84 coordinate system (EPSG:4326).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LatLng {
    pub lat: f64,
    pub lng: f64,
}

impl LatLng {
    /// Create a new coordinate
    ///
    /// # Arguments
    /// * `lat` - Latitude in degrees (-90 to 90)
    /// * `lng` - Longitude in degrees (-180 to 180)
    pub fn new(lat: f64, lng: f64) -> Self {
        Self { lat, lng }
    }

    /// Create a coordinate from an array [lng, lat] (GeoJSON format)
    pub fn from_geojson_array(arr: &[f64]) -> Option<Self> {
        if arr.len() >= 2 {
            Some(Self::new(arr[1], arr[0]))
        } else {
            None
        }
    }

    /// Convert to GeoJSON array format [lng, lat]
    pub fn to_geojson_array(&self) -> [f64; 2] {
        [self.lng, self.lat]
    }

    /// Check if coordinates are valid
    pub fn is_valid(&self) -> bool {
        self.lat >= -90.0 && self.lat <= 90.0 && self.lng >= -180.0 && self.lng <= 180.0
    }

    /// Calculate distance to another point using Haversine formula
    pub fn distance_to(&self, other: &LatLng) -> f64 {
        super::distance::haversine_distance(self, other)
    }

    /// Calculate bearing to another point
    pub fn bearing_to(&self, other: &LatLng) -> f64 {
        super::distance::calculate_bearing(self, other)
    }

    /// Create a vertex key for graph operations
    ///
    /// Rounds coordinates to 4 decimal places (~10 meter precision) to create
    /// a unique key for grouping nearby points.
    pub fn vertex_key(&self) -> String {
        format!(
            "{},{}",
            (self.lng * 10000.0).round() as i32,
            (self.lat * 10000.0).round() as i32
        )
    }
}

impl Default for LatLng {
    fn default() -> Self {
        // Default to Málaga city center
        Self::new(36.7213, -4.4214)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let point = LatLng::new(36.7213, -4.4214);
        assert_eq!(point.lat, 36.7213);
        assert_eq!(point.lng, -4.4214);
    }

    #[test]
    fn test_from_geojson_array() {
        let arr = [-4.4214, 36.7213];
        let point = LatLng::from_geojson_array(&arr).unwrap();
        assert_eq!(point.lat, 36.7213);
        assert_eq!(point.lng, -4.4214);
    }

    #[test]
    fn test_to_geojson_array() {
        let point = LatLng::new(36.7213, -4.4214);
        let arr = point.to_geojson_array();
        assert_eq!(arr, [-4.4214, 36.7213]);
    }

    #[test]
    fn test_is_valid() {
        assert!(LatLng::new(36.7213, -4.4214).is_valid());
        assert!(LatLng::new(0.0, 0.0).is_valid());
        assert!(LatLng::new(90.0, 180.0).is_valid());
        assert!(LatLng::new(-90.0, -180.0).is_valid());

        assert!(!LatLng::new(91.0, 0.0).is_valid());
        assert!(!LatLng::new(0.0, 181.0).is_valid());
        assert!(!LatLng::new(-91.0, 0.0).is_valid());
        assert!(!LatLng::new(0.0, -181.0).is_valid());
    }

    #[test]
    fn test_distance_to() {
        let point_a = LatLng::new(36.7213, -4.4214);
        let point_b = LatLng::new(36.7201, -4.4183);
        let distance = point_a.distance_to(&point_b);
        assert!(distance > 250.0 && distance < 350.0);
    }

    #[test]
    fn test_bearing_to() {
        let from = LatLng::new(36.0, -4.0);
        let to = LatLng::new(37.0, -4.0);
        let bearing = from.bearing_to(&to);
        assert!((0.0..360.0).contains(&bearing));
    }

    #[test]
    fn test_vertex_key() {
        let point = LatLng::new(36.7213, -4.4214);
        let key = point.vertex_key();
        assert!(!key.is_empty());

        // Same point should generate same key
        let point2 = LatLng::new(36.7213, -4.4214);
        assert_eq!(point.vertex_key(), point2.vertex_key());

        // Slightly different point should generate different key
        let point3 = LatLng::new(36.7214, -4.4214);
        assert_ne!(point.vertex_key(), point3.vertex_key());
    }

    #[test]
    fn test_default() {
        let point = LatLng::default();
        assert_eq!(point.lat, 36.7213);
        assert_eq!(point.lng, -4.4214);
    }

    #[test]
    fn test_copy_trait() {
        let point1 = LatLng::new(36.7213, -4.4214);
        let point2 = point1; // Should copy, not move
        assert_eq!(point1.lat, point2.lat);
        assert_eq!(point1.lng, point2.lng);
    }
}
