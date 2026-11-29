// Map types - Platform-agnostic map data structures

use crate::geometry::LatLng;

/// Map style configuration
#[derive(Debug, Clone)]
pub struct MapStyle {
    pub version: u8,
    pub sources: Vec<MapSource>,
    pub layers: Vec<MapLayer>,
}

/// Map source (raster or vector)
#[derive(Debug, Clone)]
pub struct MapSource {
    pub id: String,
    pub source_type: SourceType,
    pub tiles: Option<Vec<String>>,
    pub data: Option<String>, // For GeoJSON
}

/// Source type
#[derive(Debug, Clone)]
pub enum SourceType {
    Raster,
    Vector,
    GeoJSON,
}

/// Map layer
#[derive(Debug, Clone)]
pub struct MapLayer {
    pub id: String,
    pub layer_type: LayerType,
    pub source: String,
    pub style: LayerStyle,
}

/// Layer type
#[derive(Debug, Clone)]
pub enum LayerType {
    Line,
    Fill,
    Symbol,
    Raster,
}

/// Layer styling
#[derive(Debug, Clone)]
pub struct LayerStyle {
    pub color: Option<String>,
    pub width: Option<f64>,
    pub opacity: Option<f64>,
    pub dasharray: Option<Vec<f64>>,
}

/// Map bounds
#[derive(Debug, Clone)]
pub struct MapBounds {
    pub southwest: LatLng,
    pub northeast: LatLng,
}

impl MapBounds {
    pub fn new(sw: LatLng, ne: LatLng) -> Self {
        Self {
            southwest: sw,
            northeast: ne,
        }
    }

    pub fn extend(&mut self, point: LatLng) {
        self.southwest.lat = self.southwest.lat.min(point.lat);
        self.southwest.lng = self.southwest.lng.min(point.lng);
        self.northeast.lat = self.northeast.lat.max(point.lat);
        self.northeast.lng = self.northeast.lng.max(point.lng);
    }
}

/// Map marker
#[derive(Debug, Clone)]
pub struct Marker {
    pub id: Option<String>,
    pub position: LatLng,
    pub popup: Option<String>,
    pub icon: Option<String>,
}

/// Map popup
#[derive(Debug, Clone)]
pub struct Popup {
    pub position: LatLng,
    pub content: String,
    pub offset: Option<(f64, f64)>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_bounds_new() {
        let sw = LatLng::new(36.7, -4.5);
        let ne = LatLng::new(36.8, -4.3);
        let bounds = MapBounds::new(sw, ne);

        assert_eq!(bounds.southwest, sw);
        assert_eq!(bounds.northeast, ne);
    }

    #[test]
    fn test_map_bounds_extend() {
        let sw = LatLng::new(36.7, -4.5);
        let ne = LatLng::new(36.8, -4.3);
        let mut bounds = MapBounds::new(sw, ne);

        // Extend with a point outside the bounds
        let point = LatLng::new(36.9, -4.2);
        bounds.extend(point);

        assert_eq!(bounds.southwest.lat, 36.7); // Unchanged
        assert_eq!(bounds.northeast.lat, 36.9); // Extended
        assert_eq!(bounds.northeast.lng, -4.2); // Extended
    }
}
