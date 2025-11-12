// Tracking types

use crate::geometry::{Distance, LatLng};
use serde::{Deserialize, Serialize};

/// A single GPS tracking point
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackingPoint {
    pub position: LatLng,
    pub timestamp: u64,        // Unix timestamp in milliseconds
    pub speed: Option<f64>,    // Speed in m/s
    pub accuracy: Option<f64>, // Accuracy in meters
}

/// A complete tracked route
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackedRoute {
    pub id: String,
    pub name: String,
    pub start_time: u64,
    pub end_time: u64,
    pub points: Vec<TrackingPoint>,
    pub distance: Distance,
    pub duration: u64,      // Duration in milliseconds
    pub average_speed: f64, // m/s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tracking_point_serialization() {
        let point = TrackingPoint {
            position: LatLng::new(36.7213, -4.4214),
            timestamp: 1234567890,
            speed: Some(5.0),
            accuracy: Some(10.0),
        };

        let json = serde_json::to_string(&point).unwrap();
        let deserialized: TrackingPoint = serde_json::from_str(&json).unwrap();

        assert_eq!(point.position, deserialized.position);
        assert_eq!(point.timestamp, deserialized.timestamp);
    }
}
