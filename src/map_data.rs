use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoJSON {
    #[serde(rename = "type")]
    pub type_: String,
    pub features: Vec<Feature>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feature {
    #[serde(rename = "type")]
    pub type_: String,
    pub geometry: Geometry,
    #[serde(default)]
    pub properties: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Geometry {
    Point {
        coordinates: Vec<f32>,
    },
    LineString {
        coordinates: Vec<Vec<f32>>,
    },
    MultiLineString {
        coordinates: Vec<Vec<Vec<f32>>>,
    },
    Polygon {
        coordinates: Vec<Vec<Vec<f32>>>,
    },
    MultiPolygon {
        coordinates: Vec<Vec<Vec<Vec<f32>>>>,
    },
}

impl Geometry {
    // Extract line string coordinates for rendering
    #[allow(dead_code)]
    pub fn to_line_coords(&self) -> Vec<Vec<(f32, f32)>> {
        match self {
            Geometry::LineString { coordinates } => {
                vec![coordinates.iter().map(|c| (c[0], c[1])).collect()]
            }
            Geometry::MultiLineString { coordinates } => coordinates
                .iter()
                .map(|line| line.iter().map(|c| (c[0], c[1])).collect())
                .collect(),
            Geometry::Polygon { coordinates } => coordinates
                .iter()
                .map(|ring| ring.iter().map(|c| (c[0], c[1])).collect())
                .collect(),
            Geometry::MultiPolygon { coordinates } => coordinates
                .iter()
                .flat_map(|polygon| {
                    polygon
                        .iter()
                        .map(|ring| ring.iter().map(|c| (c[0], c[1])).collect())
                })
                .collect(),
            Geometry::Point { .. } => vec![],
        }
    }

    // Get center point of geometry
    #[allow(dead_code)]
    pub fn center(&self) -> Option<(f32, f32)> {
        match self {
            Geometry::Point { coordinates } => Some((coordinates[0], coordinates[1])),
            Geometry::LineString { coordinates } => {
                if coordinates.is_empty() {
                    return None;
                }
                let sum: (f32, f32) = coordinates
                    .iter()
                    .fold((0.0, 0.0), |acc, c| (acc.0 + c[0], acc.1 + c[1]));
                Some((
                    sum.0 / coordinates.len() as f32,
                    sum.1 / coordinates.len() as f32,
                ))
            }
            Geometry::MultiLineString { coordinates } => {
                if coordinates.is_empty() {
                    return None;
                }
                let mut total_points = 0;
                let sum = coordinates.iter().fold((0.0, 0.0), |acc, line| {
                    total_points += line.len();
                    line.iter().fold(acc, |a, c| (a.0 + c[0], a.1 + c[1]))
                });
                Some((sum.0 / total_points as f32, sum.1 / total_points as f32))
            }
            _ => None,
        }
    }

    // Get bounds of geometry
    pub fn bounds(&self) -> Option<(f32, f32, f32, f32)> {
        let coords = match self {
            Geometry::Point { coordinates } => {
                return Some((
                    coordinates[0],
                    coordinates[1],
                    coordinates[0],
                    coordinates[1],
                ))
            }
            Geometry::LineString { coordinates } => coordinates.clone(),
            Geometry::MultiLineString { coordinates } => {
                coordinates.iter().flat_map(|line| line.clone()).collect()
            }
            Geometry::Polygon { coordinates } => {
                coordinates.iter().flat_map(|ring| ring.clone()).collect()
            }
            Geometry::MultiPolygon { coordinates } => coordinates
                .iter()
                .flat_map(|polygon| polygon.iter().flat_map(|ring| ring.clone()))
                .collect(),
        };

        if coords.is_empty() {
            return None;
        }

        let mut min_lon = f32::INFINITY;
        let mut max_lon = f32::NEG_INFINITY;
        let mut min_lat = f32::INFINITY;
        let mut max_lat = f32::NEG_INFINITY;

        for coord in coords {
            min_lon = min_lon.min(coord[0]);
            max_lon = max_lon.max(coord[0]);
            min_lat = min_lat.min(coord[1]);
            max_lat = max_lat.max(coord[1]);
        }

        Some((min_lon, min_lat, max_lon, max_lat))
    }
}

impl GeoJSON {
    // Calculate bounds of all features
    pub fn bounds(&self) -> Option<(f32, f32, f32, f32)> {
        if self.features.is_empty() {
            return None;
        }

        let mut min_lon = f32::INFINITY;
        let mut max_lon = f32::NEG_INFINITY;
        let mut min_lat = f32::INFINITY;
        let mut max_lat = f32::NEG_INFINITY;

        for feature in &self.features {
            if let Some((fmin_lon, fmin_lat, fmax_lon, fmax_lat)) = feature.geometry.bounds() {
                min_lon = min_lon.min(fmin_lon);
                max_lon = max_lon.max(fmax_lon);
                min_lat = min_lat.min(fmin_lat);
                max_lat = max_lat.max(fmax_lat);
            }
        }

        if min_lon.is_infinite() {
            None
        } else {
            Some((min_lon, min_lat, max_lon, max_lat))
        }
    }

    // Calculate center of all features
    pub fn center(&self) -> Option<(f32, f32)> {
        self.bounds().map(|(min_lon, min_lat, max_lon, max_lat)| {
            ((min_lon + max_lon) / 2.0, (min_lat + max_lat) / 2.0)
        })
    }
}

// Load GeoJSON from URL
pub async fn load_geojson(url: &str) -> Result<GeoJSON, String> {
    let response = gloo_net::http::Request::get(url)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch GeoJSON: {}", e))?;

    let geojson: GeoJSON = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse GeoJSON: {}", e))?;

    Ok(geojson)
}
