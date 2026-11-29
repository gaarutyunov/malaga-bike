// Routing types

use crate::geometry::{Distance, LatLng};
use serde::{Deserialize, Serialize};

/// Information about a calculated route
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteInfo {
    /// Total distance in meters
    pub distance: Distance,
    /// Estimated duration in minutes (based on average bike speed of 15 km/h)
    pub duration_minutes: f64,
}

impl RouteInfo {
    /// Create a new RouteInfo from distance
    pub fn new(distance: Distance) -> Self {
        // Assume average bike speed of 15 km/h
        const AVERAGE_SPEED_KMH: f64 = 15.0;
        let duration_minutes = (distance / 1000.0) / AVERAGE_SPEED_KMH * 60.0;

        Self {
            distance,
            duration_minutes,
        }
    }
}

/// A complete route with all information
#[derive(Debug, Clone)]
pub struct Route {
    /// Starting point
    pub start: LatLng,
    /// Destination point
    pub end: LatLng,
    /// Indices of lanes in the route
    pub lane_indices: Vec<usize>,
    /// Nearest point on start lane
    pub start_lane_point: LatLng,
    /// Nearest point on end lane
    pub end_lane_point: LatLng,
    /// Route information
    pub info: RouteInfo,
}

/// Result of finding the nearest lane
#[derive(Debug, Clone)]
pub struct NearestLaneResult {
    /// Index of the nearest lane
    pub lane_index: usize,
    /// Distance to the nearest lane in meters
    pub distance: Distance,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_route_info_new() {
        let info = RouteInfo::new(1500.0); // 1.5 km
        assert_eq!(info.distance, 1500.0);
        // At 15 km/h, 1.5 km takes 6 minutes
        assert!((info.duration_minutes - 6.0).abs() < 0.1);
    }

    #[test]
    fn test_route_info_short_distance() {
        let info = RouteInfo::new(500.0); // 0.5 km
        assert_eq!(info.distance, 500.0);
        // At 15 km/h, 0.5 km takes 2 minutes
        assert!((info.duration_minutes - 2.0).abs() < 0.1);
    }

    #[test]
    fn test_route_info_serialization() {
        let info = RouteInfo::new(1000.0);
        let json = serde_json::to_string(&info).unwrap();
        assert!(json.contains("distance"));
        assert!(json.contains("duration_minutes"));
    }

    #[test]
    fn test_route_info_deserialization() {
        let json = r#"{"distance":1500.0,"duration_minutes":6.0}"#;
        let info: RouteInfo = serde_json::from_str(json).unwrap();
        assert_eq!(info.distance, 1500.0);
        assert_eq!(info.duration_minutes, 6.0);
    }
}
