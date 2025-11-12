// GeoJSON geometry operations
//
// Handles parsing and operations on GeoJSON geometries (LineString, MultiLineString)

use super::{haversine_distance, Distance, LatLng};
use serde::{Deserialize, Serialize};

/// GeoJSON geometry types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Geometry {
    LineString { coordinates: Vec<[f64; 2]> },
    MultiLineString { coordinates: Vec<Vec<[f64; 2]>> },
    Point { coordinates: [f64; 2] },
}

impl Geometry {
    /// Get all coordinates as LatLng points
    pub fn to_latlngs(&self) -> Vec<LatLng> {
        match self {
            Geometry::LineString { coordinates } => coordinates
                .iter()
                .filter_map(|arr| LatLng::from_geojson_array(arr))
                .collect(),
            Geometry::MultiLineString { coordinates } => coordinates
                .iter()
                .flat_map(|line| {
                    line.iter()
                        .filter_map(|arr| LatLng::from_geojson_array(arr))
                })
                .collect(),
            Geometry::Point { coordinates } => LatLng::from_geojson_array(coordinates)
                .into_iter()
                .collect(),
        }
    }

    /// Get endpoints of the geometry
    ///
    /// For LineString: returns [first, last]
    /// For MultiLineString: returns endpoints of all line segments
    pub fn endpoints(&self) -> Vec<LatLng> {
        match self {
            Geometry::LineString { coordinates } => {
                let mut endpoints = Vec::new();
                if let Some(first) = coordinates.first() {
                    if let Some(point) = LatLng::from_geojson_array(first) {
                        endpoints.push(point);
                    }
                }
                if let Some(last) = coordinates.last() {
                    if let Some(point) = LatLng::from_geojson_array(last) {
                        endpoints.push(point);
                    }
                }
                endpoints
            }
            Geometry::MultiLineString { coordinates } => {
                let mut endpoints = Vec::new();
                for line in coordinates {
                    if let Some(first) = line.first() {
                        if let Some(point) = LatLng::from_geojson_array(first) {
                            endpoints.push(point);
                        }
                    }
                    if let Some(last) = line.last() {
                        if let Some(point) = LatLng::from_geojson_array(last) {
                            endpoints.push(point);
                        }
                    }
                }
                endpoints
            }
            Geometry::Point { coordinates } => LatLng::from_geojson_array(coordinates)
                .into_iter()
                .collect(),
        }
    }

    /// Calculate total length of the geometry in meters
    pub fn length(&self) -> Distance {
        match self {
            Geometry::LineString { coordinates } => calculate_line_length(coordinates),
            Geometry::MultiLineString { coordinates } => coordinates
                .iter()
                .map(|line| calculate_line_length(line))
                .sum(),
            Geometry::Point { .. } => 0.0,
        }
    }
}

/// Calculate length of a line string
fn calculate_line_length(coordinates: &[[f64; 2]]) -> Distance {
    let mut total_length = 0.0;

    for window in coordinates.windows(2) {
        if let (Some(p1), Some(p2)) = (
            LatLng::from_geojson_array(&window[0]),
            LatLng::from_geojson_array(&window[1]),
        ) {
            total_length += haversine_distance(&p1, &p2);
        }
    }

    total_length
}

/// GeoJSON Feature
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feature {
    #[serde(rename = "type")]
    pub type_: String,
    pub geometry: Geometry,
    pub properties: serde_json::Value,
}

impl Feature {
    /// Get a property value as a string
    pub fn get_property_str(&self, key: &str) -> Option<&str> {
        self.properties.get(key).and_then(|v| v.as_str())
    }

    /// Get geometry endpoints
    pub fn endpoints(&self) -> Vec<LatLng> {
        self.geometry.endpoints()
    }

    /// Get geometry length
    pub fn length(&self) -> Distance {
        self.geometry.length()
    }
}

/// GeoJSON FeatureCollection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureCollection {
    #[serde(rename = "type")]
    pub type_: String,
    pub features: Vec<Feature>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linestring_to_latlngs() {
        let geom = Geometry::LineString {
            coordinates: vec![[-4.4214, 36.7213], [-4.4183, 36.7201]],
        };
        let points = geom.to_latlngs();
        assert_eq!(points.len(), 2);
        assert_eq!(points[0].lat, 36.7213);
        assert_eq!(points[0].lng, -4.4214);
    }

    #[test]
    fn test_multilinestring_to_latlngs() {
        let geom = Geometry::MultiLineString {
            coordinates: vec![
                vec![[-4.4214, 36.7213], [-4.4183, 36.7201]],
                vec![[-4.4183, 36.7201], [-4.4150, 36.7190]],
            ],
        };
        let points = geom.to_latlngs();
        assert_eq!(points.len(), 4);
    }

    #[test]
    fn test_linestring_endpoints() {
        let geom = Geometry::LineString {
            coordinates: vec![[-4.4214, 36.7213], [-4.4200, 36.7205], [-4.4183, 36.7201]],
        };
        let endpoints = geom.endpoints();
        assert_eq!(endpoints.len(), 2);
        assert_eq!(endpoints[0].lng, -4.4214); // First
        assert_eq!(endpoints[1].lng, -4.4183); // Last
    }

    #[test]
    fn test_linestring_length() {
        let geom = Geometry::LineString {
            coordinates: vec![[-4.4214, 36.7213], [-4.4183, 36.7201]],
        };
        let length = geom.length();
        assert!(length > 250.0 && length < 350.0); // ~300 meters
    }

    #[test]
    fn test_multilinestring_length() {
        let geom = Geometry::MultiLineString {
            coordinates: vec![
                vec![[-4.4214, 36.7213], [-4.4183, 36.7201]],
                vec![[-4.4183, 36.7201], [-4.4150, 36.7190]],
            ],
        };
        let length = geom.length();
        assert!(length > 500.0); // At least 2 segments
    }

    #[test]
    fn test_feature_get_property() {
        let json = r#"{
            "type": "Feature",
            "geometry": {
                "type": "Point",
                "coordinates": [-4.4214, 36.7213]
            },
            "properties": {
                "name": "Test",
                "description": "A test feature"
            }
        }"#;

        let feature: Feature = serde_json::from_str(json).unwrap();
        assert_eq!(feature.get_property_str("name"), Some("Test"));
        assert_eq!(
            feature.get_property_str("description"),
            Some("A test feature")
        );
        assert_eq!(feature.get_property_str("missing"), None);
    }

    #[test]
    fn test_feature_collection_deserialization() {
        let json = r#"{
            "type": "FeatureCollection",
            "features": [
                {
                    "type": "Feature",
                    "geometry": {
                        "type": "LineString",
                        "coordinates": [[-4.4214, 36.7213], [-4.4183, 36.7201]]
                    },
                    "properties": {}
                }
            ]
        }"#;

        let collection: FeatureCollection = serde_json::from_str(json).unwrap();
        assert_eq!(collection.features.len(), 1);
        assert_eq!(collection.type_, "FeatureCollection");
    }
}
