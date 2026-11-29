// Graph builder - Constructs bike lane connectivity graph

use super::types::{ConnectionType, LaneConnection, LaneGraph};
use crate::geometry::geojson::FeatureCollection;

/// Build a bike lane graph from GeoJSON features
///
/// This creates a graph where:
/// - Nodes are bike lanes (features)
/// - Edges are connections between lanes (shared endpoints or geometric intersections)
///
/// The graph is used for routing algorithms to find paths through the bike lane network.
///
/// # Arguments
/// * `collection` - GeoJSON FeatureCollection containing bike lane features
///
/// # Returns
/// A LaneGraph with all connections populated
pub fn build_lane_graph(collection: &FeatureCollection) -> LaneGraph {
    let mut graph = LaneGraph::new();
    graph.features = collection.features.clone();

    // First pass: Group lanes by their endpoints
    build_vertex_index(&mut graph);

    // Second pass: Build lane-to-lane connections based on shared endpoints
    build_endpoint_connections(&mut graph);

    // Note: Geometric intersection detection would require a geometry library
    // For now, we only use endpoint connections which covers most cases

    graph
}

/// Build an index of which lanes use each vertex
fn build_vertex_index(graph: &mut LaneGraph) {
    for (lane_index, feature) in graph.features.iter_mut().enumerate() {
        // Add lane index to feature properties for later lookup
        if let Some(props) = feature.properties.as_object_mut() {
            props.insert("laneIndex".to_string(), serde_json::json!(lane_index));
        }

        // Get endpoints and add to vertex index
        let endpoints = feature.endpoints();
        for endpoint in endpoints {
            let key = endpoint.vertex_key();
            graph
                .lanes_by_vertex
                .entry(key)
                .or_default()
                .push(lane_index);
        }
    }
}

/// Build connections between lanes that share endpoints
fn build_endpoint_connections(graph: &mut LaneGraph) {
    // For each lane
    for lane_index in 0..graph.features.len() {
        let feature = &graph.features[lane_index];
        let endpoints = feature.endpoints();

        // For each endpoint of this lane
        for endpoint in endpoints {
            let key = endpoint.vertex_key();

            // Find all lanes that share this vertex
            if let Some(connected_lane_indices) = graph.lanes_by_vertex.get(&key) {
                for &other_lane_index in connected_lane_indices {
                    // Skip self-connections
                    if other_lane_index == lane_index {
                        continue;
                    }

                    // Check if connection already exists
                    let connections = graph.connections.entry(lane_index).or_default();

                    if !connections.iter().any(|c| c.to_lane == other_lane_index) {
                        connections.push(LaneConnection {
                            to_lane: other_lane_index,
                            connection_type: ConnectionType::Endpoint,
                            shared_vertex: Some(key.clone()),
                            intersection_point: None,
                        });
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::geojson::{Feature, Geometry};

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
    fn test_build_empty_graph() {
        let collection = FeatureCollection {
            type_: "FeatureCollection".to_string(),
            features: vec![],
        };
        let graph = build_lane_graph(&collection);
        assert_eq!(graph.lane_count(), 0);
        assert_eq!(graph.connections.len(), 0);
    }

    #[test]
    fn test_build_single_lane_graph() {
        let feature = create_test_feature(vec![[-4.4214, 36.7213], [-4.4183, 36.7201]]);
        let collection = FeatureCollection {
            type_: "FeatureCollection".to_string(),
            features: vec![feature],
        };
        let graph = build_lane_graph(&collection);
        assert_eq!(graph.lane_count(), 1);
        // Single lane has no connections (no entry in HashMap)
        assert!(graph.connections.get(&0).map_or(true, |c| c.is_empty()));
    }

    #[test]
    fn test_build_connected_lanes() {
        // Two lanes that share an endpoint
        let feature1 = create_test_feature(vec![[-4.4214, 36.7213], [-4.4183, 36.7201]]);
        let feature2 = create_test_feature(vec![[-4.4183, 36.7201], [-4.4150, 36.7190]]);

        let collection = FeatureCollection {
            type_: "FeatureCollection".to_string(),
            features: vec![feature1, feature2],
        };

        let graph = build_lane_graph(&collection);
        assert_eq!(graph.lane_count(), 2);

        // Both lanes should be connected to each other
        let connections_0 = graph.get_connections(0).unwrap();
        assert_eq!(connections_0.len(), 1);
        assert_eq!(connections_0[0].to_lane, 1);
        assert_eq!(connections_0[0].connection_type, ConnectionType::Endpoint);

        let connections_1 = graph.get_connections(1).unwrap();
        assert_eq!(connections_1.len(), 1);
        assert_eq!(connections_1[0].to_lane, 0);
    }

    #[test]
    fn test_graph_statistics() {
        let feature1 = create_test_feature(vec![[-4.4214, 36.7213], [-4.4183, 36.7201]]);
        let feature2 = create_test_feature(vec![[-4.4183, 36.7201], [-4.4150, 36.7190]]);
        let feature3 = create_test_feature(vec![[-4.5000, 36.8000], [-4.4900, 36.7900]]); // Isolated

        let collection = FeatureCollection {
            type_: "FeatureCollection".to_string(),
            features: vec![feature1, feature2, feature3],
        };

        let graph = build_lane_graph(&collection);
        let stats = graph.statistics();

        assert_eq!(stats.total_lanes, 3);
        assert_eq!(stats.connected_lanes, 2);
        assert_eq!(stats.isolated_lanes, 1);
        assert!(stats.average_connections_per_lane > 0.0);
    }
}
