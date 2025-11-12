// Routing algorithms for finding paths through the bike lane network

use super::types::LaneGraph;
use crate::geometry::Distance;
use std::collections::{HashMap, HashSet, VecDeque};

/// Result of a route calculation
#[derive(Debug, Clone)]
pub struct RouteResult {
    /// Indices of lanes in the route (in order)
    pub lane_indices: Vec<usize>,
    /// Total distance of the route in meters
    pub distance: Distance,
}

/// Find a route from one lane to another using BFS
///
/// This implements a breadth-first search to find any connected path between
/// two lanes. For finding the shortest path by distance, use find_shortest_route.
///
/// # Arguments
/// * `graph` - The bike lane graph
/// * `start_lane_index` - Index of the starting lane
/// * `end_lane_index` - Index of the destination lane
///
/// # Returns
/// * `Some(RouteResult)` if a route exists
/// * `None` if no route can be found
pub fn find_route(
    graph: &LaneGraph,
    start_lane_index: usize,
    end_lane_index: usize,
) -> Option<RouteResult> {
    // If start and end are the same
    if start_lane_index == end_lane_index {
        return Some(RouteResult {
            lane_indices: vec![start_lane_index],
            distance: 0.0,
        });
    }

    // BFS to find any connected path
    let mut visited = HashSet::new();
    let mut previous: HashMap<usize, usize> = HashMap::new();
    let mut queue = VecDeque::new();

    queue.push_back(start_lane_index);
    visited.insert(start_lane_index);

    // Search for a path
    while let Some(current) = queue.pop_front() {
        // Found the destination
        if current == end_lane_index {
            break;
        }

        // Check all connected lanes
        if let Some(connections) = graph.get_connections(current) {
            for conn in connections {
                if !visited.contains(&conn.to_lane) {
                    visited.insert(conn.to_lane);
                    previous.insert(conn.to_lane, current);
                    queue.push_back(conn.to_lane);
                }
            }
        }
    }

    // Reconstruct path if we found the destination
    if !previous.contains_key(&end_lane_index) && start_lane_index != end_lane_index {
        return None; // No path found
    }

    // Reconstruct the path
    let mut path = Vec::new();
    let mut current = end_lane_index;

    while current != start_lane_index {
        path.push(current);
        current = match previous.get(&current) {
            Some(&prev) => prev,
            None => break,
        };
    }
    path.push(start_lane_index);
    path.reverse();

    // Calculate total distance
    let distance = calculate_path_distance(graph, &path);

    Some(RouteResult {
        lane_indices: path,
        distance,
    })
}

/// Calculate the total distance of a path through lanes
fn calculate_path_distance(graph: &LaneGraph, lane_indices: &[usize]) -> Distance {
    lane_indices
        .iter()
        .filter_map(|&idx| graph.get_lane(idx))
        .map(|feature| feature.length())
        .sum()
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
    fn test_find_route_same_lane() {
        let feature = create_test_feature(vec![[-4.4214, 36.7213], [-4.4183, 36.7201]]);
        let collection = FeatureCollection {
            type_: "FeatureCollection".to_string(),
            features: vec![feature],
        };
        let graph = build_lane_graph(&collection);

        let result = find_route(&graph, 0, 0);
        assert!(result.is_some());
        let route = result.unwrap();
        assert_eq!(route.lane_indices, vec![0]);
        assert_eq!(route.distance, 0.0);
    }

    #[test]
    fn test_find_route_connected_lanes() {
        // Two lanes that share an endpoint
        let feature1 = create_test_feature(vec![[-4.4214, 36.7213], [-4.4183, 36.7201]]);
        let feature2 = create_test_feature(vec![[-4.4183, 36.7201], [-4.4150, 36.7190]]);

        let collection = FeatureCollection {
            type_: "FeatureCollection".to_string(),
            features: vec![feature1, feature2],
        };

        let graph = build_lane_graph(&collection);
        let result = find_route(&graph, 0, 1);

        assert!(result.is_some());
        let route = result.unwrap();
        assert_eq!(route.lane_indices, vec![0, 1]);
        assert!(route.distance > 0.0);
    }

    #[test]
    fn test_find_route_no_path() {
        // Two isolated lanes
        let feature1 = create_test_feature(vec![[-4.4214, 36.7213], [-4.4183, 36.7201]]);
        let feature2 = create_test_feature(vec![[-4.5000, 36.8000], [-4.4900, 36.7900]]);

        let collection = FeatureCollection {
            type_: "FeatureCollection".to_string(),
            features: vec![feature1, feature2],
        };

        let graph = build_lane_graph(&collection);
        let result = find_route(&graph, 0, 1);

        assert!(result.is_none());
    }

    #[test]
    fn test_find_route_multi_hop() {
        // Three connected lanes: 0 -> 1 -> 2
        let feature1 = create_test_feature(vec![[-4.4214, 36.7213], [-4.4183, 36.7201]]);
        let feature2 = create_test_feature(vec![[-4.4183, 36.7201], [-4.4150, 36.7190]]);
        let feature3 = create_test_feature(vec![[-4.4150, 36.7190], [-4.4100, 36.7180]]);

        let collection = FeatureCollection {
            type_: "FeatureCollection".to_string(),
            features: vec![feature1, feature2, feature3],
        };

        let graph = build_lane_graph(&collection);
        let result = find_route(&graph, 0, 2);

        assert!(result.is_some());
        let route = result.unwrap();
        assert_eq!(route.lane_indices.len(), 3);
        assert_eq!(route.lane_indices[0], 0);
        assert_eq!(route.lane_indices[2], 2);
        assert!(route.distance > 0.0);
    }
}
