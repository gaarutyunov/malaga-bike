// Route recorder - Records GPS tracks

use super::types::{TrackedRoute, TrackingPoint};
use crate::geometry::Distance;

/// Minimum distance between points to avoid GPS noise (meters)
const MIN_POINT_DISTANCE: f64 = 2.0;

/// Route recorder
pub struct RouteRecorder {
    points: Vec<TrackingPoint>,
    start_time: u64,
    total_distance: Distance,
}

impl RouteRecorder {
    /// Create a new route recorder
    pub fn new(start_time: u64) -> Self {
        Self {
            points: Vec::new(),
            start_time,
            total_distance: 0.0,
        }
    }

    /// Add a tracking point
    ///
    /// Only adds the point if it's far enough from the last point (to reduce GPS noise)
    pub fn add_point(&mut self, point: TrackingPoint) {
        if let Some(last_point) = self.points.last() {
            let distance = point.position.distance_to(&last_point.position);

            // Only add if moved more than minimum distance
            if distance > MIN_POINT_DISTANCE {
                self.total_distance += distance;
                self.points.push(point);
            }
        } else {
            // First point
            self.points.push(point);
        }
    }

    /// Finalize the route and return the tracked route
    pub fn finalize(self, end_time: u64, route_name: String) -> TrackedRoute {
        let duration = end_time.saturating_sub(self.start_time);
        let average_speed = if duration > 0 {
            self.total_distance / (duration as f64 / 1000.0)
        } else {
            0.0
        };

        TrackedRoute {
            id: self.start_time.to_string(),
            name: route_name,
            start_time: self.start_time,
            end_time,
            points: self.points,
            distance: self.total_distance,
            duration,
            average_speed,
        }
    }

    /// Get current distance
    pub fn distance(&self) -> Distance {
        self.total_distance
    }

    /// Get number of points recorded
    pub fn point_count(&self) -> usize {
        self.points.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::LatLng;

    #[test]
    fn test_route_recorder_new() {
        let recorder = RouteRecorder::new(1000);
        assert_eq!(recorder.point_count(), 0);
        assert_eq!(recorder.distance(), 0.0);
    }

    #[test]
    fn test_route_recorder_add_point() {
        let mut recorder = RouteRecorder::new(1000);

        let point1 = TrackingPoint {
            position: LatLng::new(36.7213, -4.4214),
            timestamp: 1000,
            speed: None,
            accuracy: None,
        };

        recorder.add_point(point1);
        assert_eq!(recorder.point_count(), 1);

        // Add point that's far enough away
        let point2 = TrackingPoint {
            position: LatLng::new(36.7220, -4.4220),
            timestamp: 2000,
            speed: None,
            accuracy: None,
        };

        recorder.add_point(point2);
        assert_eq!(recorder.point_count(), 2);
        assert!(recorder.distance() > 0.0);
    }

    #[test]
    fn test_route_recorder_finalize() {
        let mut recorder = RouteRecorder::new(1000);

        recorder.add_point(TrackingPoint {
            position: LatLng::new(36.7213, -4.4214),
            timestamp: 1000,
            speed: None,
            accuracy: None,
        });

        recorder.add_point(TrackingPoint {
            position: LatLng::new(36.7220, -4.4220),
            timestamp: 2000,
            speed: None,
            accuracy: None,
        });

        let route = recorder.finalize(3000, "Test Route".to_string());

        assert_eq!(route.name, "Test Route");
        assert_eq!(route.start_time, 1000);
        assert_eq!(route.end_time, 3000);
        assert_eq!(route.points.len(), 2);
        assert!(route.distance > 0.0);
    }
}
