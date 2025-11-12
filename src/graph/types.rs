// Graph data structures for bike lane network

use crate::geometry::geojson::Feature;
use crate::geometry::LatLng;
use std::collections::HashMap;

/// Type of connection between bike lanes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionType {
    /// Lanes share an endpoint
    Endpoint,
    /// Lanes intersect geometrically
    Geometric,
}

/// Connection from one lane to another
#[derive(Debug, Clone)]
pub struct LaneConnection {
    /// Index of the target lane
    pub to_lane: usize,
    /// Type of connection
    pub connection_type: ConnectionType,
    /// Shared vertex key (for endpoint connections)
    pub shared_vertex: Option<String>,
    /// Intersection point (for geometric connections)
    pub intersection_point: Option<LatLng>,
}

/// Bike lane connectivity graph
///
/// This graph represents how bike lanes are connected to each other.
/// Nodes are bike lanes, edges are connections (shared endpoints or intersections).
#[derive(Debug, Clone)]
pub struct LaneGraph {
    /// Bike lane features
    pub features: Vec<Feature>,

    /// Map from lane index to list of connected lanes
    pub connections: HashMap<usize, Vec<LaneConnection>>,

    /// Map from vertex key to list of lane indices using that vertex
    pub lanes_by_vertex: HashMap<String, Vec<usize>>,
}

impl LaneGraph {
    /// Create a new empty graph
    pub fn new() -> Self {
        Self {
            features: Vec::new(),
            connections: HashMap::new(),
            lanes_by_vertex: HashMap::new(),
        }
    }

    /// Get the number of lanes in the graph
    pub fn lane_count(&self) -> usize {
        self.features.len()
    }

    /// Get connections for a specific lane
    pub fn get_connections(&self, lane_index: usize) -> Option<&[LaneConnection]> {
        self.connections.get(&lane_index).map(|v| v.as_slice())
    }

    /// Get lanes that share a specific vertex
    pub fn get_lanes_at_vertex(&self, vertex_key: &str) -> Option<&[usize]> {
        self.lanes_by_vertex.get(vertex_key).map(|v| v.as_slice())
    }

    /// Get a lane feature by index
    pub fn get_lane(&self, lane_index: usize) -> Option<&Feature> {
        self.features.get(lane_index)
    }

    /// Calculate statistics about the graph
    pub fn statistics(&self) -> GraphStatistics {
        let total_connections = self
            .connections
            .values()
            .map(|conns| conns.len())
            .sum::<usize>();

        let endpoint_connections = self
            .connections
            .values()
            .flat_map(|conns| conns.iter())
            .filter(|conn| conn.connection_type == ConnectionType::Endpoint)
            .count();

        let geometric_connections = self
            .connections
            .values()
            .flat_map(|conns| conns.iter())
            .filter(|conn| conn.connection_type == ConnectionType::Geometric)
            .count();

        let connected_lanes = self
            .connections
            .values()
            .filter(|conns| !conns.is_empty())
            .count();

        let isolated_lanes = self.lane_count() - connected_lanes;

        GraphStatistics {
            total_lanes: self.lane_count(),
            connected_lanes,
            isolated_lanes,
            total_connections,
            endpoint_connections,
            geometric_connections,
            average_connections_per_lane: if self.lane_count() > 0 {
                total_connections as f64 / self.lane_count() as f64
            } else {
                0.0
            },
        }
    }
}

impl Default for LaneGraph {
    fn default() -> Self {
        Self::new()
    }
}

/// Statistics about a lane graph
#[derive(Debug, Clone)]
pub struct GraphStatistics {
    pub total_lanes: usize,
    pub connected_lanes: usize,
    pub isolated_lanes: usize,
    pub total_connections: usize,
    pub endpoint_connections: usize,
    pub geometric_connections: usize,
    pub average_connections_per_lane: f64,
}

impl std::fmt::Display for GraphStatistics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "=== Bike Lane Graph Statistics ===")?;
        writeln!(f, "Total lanes: {}", self.total_lanes)?;
        writeln!(f, "Connected lanes: {}", self.connected_lanes)?;
        writeln!(f, "Isolated lanes: {}", self.isolated_lanes)?;
        writeln!(f, "Total connections: {}", self.total_connections)?;
        writeln!(f, "  - Endpoint connections: {}", self.endpoint_connections)?;
        writeln!(
            f,
            "  - Geometric intersections: {}",
            self.geometric_connections
        )?;
        writeln!(
            f,
            "Average connections per lane: {:.1}",
            self.average_connections_per_lane
        )?;
        write!(f, "==================================")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_graph() {
        let graph = LaneGraph::new();
        assert_eq!(graph.lane_count(), 0);
        assert!(graph.connections.is_empty());
        assert!(graph.lanes_by_vertex.is_empty());
    }

    #[test]
    fn test_connection_type_equality() {
        assert_eq!(ConnectionType::Endpoint, ConnectionType::Endpoint);
        assert_eq!(ConnectionType::Geometric, ConnectionType::Geometric);
        assert_ne!(ConnectionType::Endpoint, ConnectionType::Geometric);
    }

    #[test]
    fn test_statistics_empty_graph() {
        let graph = LaneGraph::new();
        let stats = graph.statistics();
        assert_eq!(stats.total_lanes, 0);
        assert_eq!(stats.connected_lanes, 0);
        assert_eq!(stats.isolated_lanes, 0);
        assert_eq!(stats.total_connections, 0);
    }
}
