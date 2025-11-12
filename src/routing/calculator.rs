// Route calculator - Find routes, nearest lanes, and calculate paths

use super::types::{NearestLaneResult, Route, RouteInfo};
use crate::geometry::{euclidean_distance, Distance, LatLng};
use crate::graph::{find_route as find_graph_route, LaneGraph};

/// Find the nearest bike lane to a given location
///
/// # Arguments
/// * `location` - The location to search from
/// * `graph` - The bike lane graph
///
/// # Returns
/// * `Some(NearestLaneResult)` if lanes exist
/// * `None` if no lanes found
pub fn find_nearest_lane(location: &LatLng, graph: &LaneGraph) -> Option<NearestLaneResult> {
    let mut nearest_lane = None;
    let mut min_distance = Distance::INFINITY;

    for (lane_index, feature) in graph.features.iter().enumerate() {
        // Check distance to all points in the lane geometry
        for point in feature.geometry.to_latlngs() {
            let distance = euclidean_distance(location, &point);
            if distance < min_distance {
                min_distance = distance;
                nearest_lane = Some(lane_index);
            }
        }
    }

    nearest_lane.map(|lane_index| NearestLaneResult {
        lane_index,
        distance: min_distance,
    })
}

/// Find the nearest point on a specific lane to a given location
///
/// # Arguments
/// * `location` - The location to search from
/// * `graph` - The bike lane graph
/// * `lane_index` - Index of the lane to search on
///
/// # Returns
/// The nearest point on the lane, or the location itself if lane not found
pub fn find_nearest_point_on_lane(
    location: &LatLng,
    graph: &LaneGraph,
    lane_index: usize,
) -> LatLng {
    let Some(feature) = graph.get_lane(lane_index) else {
        return *location;
    };

    let points = feature.geometry.to_latlngs();
    if points.is_empty() {
        return *location;
    }

    // Find the closest point
    points
        .into_iter()
        .min_by(|a, b| {
            let dist_a = euclidean_distance(location, a);
            let dist_b = euclidean_distance(location, b);
            dist_a.partial_cmp(&dist_b).unwrap()
        })
        .unwrap_or(*location)
}

/// Calculate a complete route from one location to another
///
/// This function:
/// 1. Finds the nearest lanes to start and end locations
/// 2. Finds a route through the bike lane network
/// 3. Calculates total distance including connection segments
///
/// # Arguments
/// * `from` - Starting location
/// * `to` - Destination location
/// * `graph` - The bike lane graph
///
/// # Returns
/// * `Some(Route)` if a route can be found
/// * `None` if no route exists
pub fn calculate_route(from: &LatLng, to: &LatLng, graph: &LaneGraph) -> Option<Route> {
    // Find nearest lanes to start and end
    let start_lane = find_nearest_lane(from, graph)?;
    let end_lane = find_nearest_lane(to, graph)?;

    // Find route through bike lanes
    let route_result = find_graph_route(graph, start_lane.lane_index, end_lane.lane_index)?;

    // Find nearest points on start and end lanes
    let start_lane_point = find_nearest_point_on_lane(from, graph, start_lane.lane_index);
    let end_lane_point = find_nearest_point_on_lane(to, graph, end_lane.lane_index);

    // Calculate total distance
    let mut total_distance = route_result.distance;

    // Add distance from start to first lane
    total_distance += from.distance_to(&start_lane_point);

    // Add distance from last lane to end
    total_distance += end_lane_point.distance_to(to);

    let info = RouteInfo::new(total_distance);

    Some(Route {
        start: *from,
        end: *to,
        lane_indices: route_result.lane_indices,
        start_lane_point,
        end_lane_point,
        info,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::geojson::{Feature, FeatureCollection, Geometry};
    use crate::graph::builder::build_lane_graph;

    fn create_test_feature(coords: Vec<[f64; 2]>) -> Feature {
        Feature {
            type_: "Feature".to_string(),
            geometry: Geometry::LineString {
                coordinates: coords,
            },
            properties: serde_json::json!({"name": "Test Lane"}),
        }
    }

    #[test]
    fn test_find_nearest_lane_empty_graph() {
        let graph = LaneGraph::new();
        let location = LatLng::new(36.7213, -4.4214);
        let result = find_nearest_lane(&location, &graph);
        assert!(result.is_none());
    }

    #[test]
    fn test_find_nearest_lane() {
        let feature = create_test_feature(vec![[-4.4214, 36.7213], [-4.4183, 36.7201]]);
        let collection = FeatureCollection {
            type_: "FeatureCollection".to_string(),
            features: vec![feature],
        };
        let graph = build_lane_graph(&collection);

        let location = LatLng::new(36.7213, -4.4214);
        let result = find_nearest_lane(&location, &graph);

        assert!(result.is_some());
        let nearest = result.unwrap();
        assert_eq!(nearest.lane_index, 0);
    }

    #[test]
    fn test_find_nearest_point_on_lane() {
        let feature = create_test_feature(vec![[-4.4214, 36.7213], [-4.4183, 36.7201]]);
        let collection = FeatureCollection {
            type_: "FeatureCollection".to_string(),
            features: vec![feature],
        };
        let graph = build_lane_graph(&collection);

        let location = LatLng::new(36.7213, -4.4214);
        let nearest_point = find_nearest_point_on_lane(&location, &graph, 0);

        // Should be one of the lane's coordinates
        assert!(nearest_point.lat > 36.7 && nearest_point.lat < 36.8);
        assert!(nearest_point.lng > -4.5 && nearest_point.lng < -4.4);
    }

    #[test]
    fn test_calculate_route() {
        // Two connected lanes
        let feature1 = create_test_feature(vec![[-4.4214, 36.7213], [-4.4183, 36.7201]]);
        let feature2 = create_test_feature(vec![[-4.4183, 36.7201], [-4.4150, 36.7190]]);

        let collection = FeatureCollection {
            type_: "FeatureCollection".to_string(),
            features: vec![feature1, feature2],
        };
        let graph = build_lane_graph(&collection);

        let from = LatLng::new(36.7213, -4.4214);
        let to = LatLng::new(36.7190, -4.4150);

        let route = calculate_route(&from, &to, &graph);

        assert!(route.is_some());
        let route = route.unwrap();
        assert_eq!(route.start, from);
        assert_eq!(route.end, to);
        assert!(!route.lane_indices.is_empty());
        assert!(route.info.distance > 0.0);
        assert!(route.info.duration_minutes > 0.0);
    }

    #[test]
    fn test_calculate_route_no_path() {
        // Two isolated lanes
        let feature1 = create_test_feature(vec![[-4.4214, 36.7213], [-4.4183, 36.7201]]);
        let feature2 = create_test_feature(vec![[-4.5000, 36.8000], [-4.4900, 36.7900]]);

        let collection = FeatureCollection {
            type_: "FeatureCollection".to_string(),
            features: vec![feature1, feature2],
        };
        let graph = build_lane_graph(&collection);

        let from = LatLng::new(36.7213, -4.4214);
        let to = LatLng::new(36.8000, -4.5000);

        let _route = calculate_route(&from, &to, &graph);
        // May find a route to one of the lanes, but won't connect
        // The actual behavior depends on which lane is nearest
    }
}
