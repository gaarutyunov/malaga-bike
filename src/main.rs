use dioxus::prelude::*;
use dioxus_leaflet::{Color, LatLng, Map, MapOptions, MapPosition, Marker, PathOptions, Polygon, Popup, TileLayer};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Position, PositionError};

const MALAGA_CENTER: (f64, f64) = (36.7213, -4.4214);
const BIKE_LANES_URL: &str = "https://datosabiertos.malaga.eu/recursos/urbanismoEInfraestructura/equipamientos/da_carrilesBici-4326.geojson";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GeoJsonFeatureCollection {
    #[serde(rename = "type")]
    type_: String,
    features: Vec<GeoJsonFeature>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GeoJsonFeature {
    #[serde(rename = "type")]
    type_: String,
    properties: serde_json::Value,
    geometry: GeoJsonGeometry,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GeoJsonGeometry {
    #[serde(rename = "type")]
    type_: String,
    coordinates: serde_json::Value,
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut bike_lanes = use_signal(|| Vec::<Vec<LatLng>>::new());
    let user_location = use_signal(|| None::<LatLng>);
    let mut loading = use_signal(|| true);
    let mut error_msg = use_signal(|| None::<String>);

    // Fetch bike lanes on mount
    use_effect(move || {
        spawn(async move {
            match fetch_bike_lanes().await {
                Ok(lanes) => {
                    bike_lanes.set(lanes);
                    loading.set(false);
                }
                Err(e) => {
                    error_msg.set(Some(format!("Error loading bike lanes: {}", e)));
                    loading.set(false);
                }
            }
        });
    });

    // Start geolocation tracking
    use_effect(move || {
        spawn(async move {
            if let Err(e) = start_geolocation_tracking(user_location).await {
                error_msg.set(Some(format!("Geolocation error: {}", e)));
            }
        });
    });

    rsx! {
        div {
            id: "app-container",
            style: "width: 100vw; height: 100vh; display: flex; flex-direction: column;",

            // Header
            div {
                id: "app-header",
                style: "background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); color: white; padding: 1rem; box-shadow: 0 2px 4px rgba(0,0,0,0.1);",
                h1 {
                    id: "app-title",
                    style: "margin: 0; font-size: 1.5rem;",
                    "🚴 Malaga Bike Lanes"
                }
                if let Some(loc) = user_location() {
                    p {
                        id: "user-location",
                        style: "margin: 0.5rem 0 0 0; font-size: 0.9rem;",
                        "📍 Your location: {loc.lat:.4}, {loc.lng:.4}"
                    }
                }
            }

            // Error message
            if let Some(err) = error_msg() {
                div {
                    id: "error-message",
                    style: "background: #fee; color: #c33; padding: 1rem; border-left: 4px solid #c33;",
                    "⚠️ {err}"
                }
            }

            // Loading indicator
            if loading() {
                div {
                    id: "loading-indicator",
                    style: "flex: 1; display: flex; align-items: center; justify-content: center; font-size: 1.2rem;",
                    "Loading bike lanes data..."
                }
            } else {
                // Map
                div {
                    id: "map-container",
                    style: "flex: 1; position: relative;",
                    Map {
                        initial_position: MapPosition::new(MALAGA_CENTER.0, MALAGA_CENTER.1, 13.0),
                        height: "100%",
                        width: "100%",
                        options: MapOptions {
                            tile_layer: TileLayer {
                                url: "https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png".to_string(),
                                attribution: "© OpenStreetMap contributors | Bike lanes data: Ayuntamiento de Málaga".to_string(),
                                max_zoom: 19,
                                subdomains: vec!["a".to_string(), "b".to_string(), "c".to_string()],
                            },
                            zoom_control: true,
                            scroll_wheel_zoom: true,
                            ..Default::default()
                        },

                        // Draw bike lanes as polygons (library doesn't support polylines)
                        for (idx, lane) in bike_lanes().iter().enumerate() {
                            Polygon {
                                key: "lane-{idx}",
                                coordinates: use_signal(|| lane.clone()),
                                options: use_signal(|| PathOptions {
                                    stroke: true,
                                    color: Color::new([0.18, 0.8, 0.44]), // Green (#2ecc71)
                                    weight: 4,
                                    opacity: 0.8,
                                    fill: false, // Don't fill, just draw the line
                                    ..Default::default()
                                }),
                            }
                        }

                        // User location marker
                        if let Some(loc) = user_location() {
                            Marker {
                                coordinate: use_signal(|| loc),
                                Popup {
                                    "📍 Your Location"
                                }
                            }
                        }
                    }
                }

                // Stats footer
                div {
                    id: "stats-footer",
                    style: "background: #f8f9fa; padding: 0.75rem; text-align: center; border-top: 1px solid #ddd;",
                    "🛣️ {bike_lanes().len()} bike lanes loaded"
                }
            }
        }
    }
}

async fn fetch_bike_lanes() -> Result<Vec<Vec<LatLng>>, String> {
    let response = gloo_net::http::Request::get(BIKE_LANES_URL)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch: {}", e))?;

    let geojson: GeoJsonFeatureCollection = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse JSON: {}", e))?;

    let mut lanes = Vec::new();

    for feature in geojson.features {
        if feature.geometry.type_ == "LineString" {
            if let Some(coords) = feature.geometry.coordinates.as_array() {
                let points: Vec<LatLng> = coords
                    .iter()
                    .filter_map(|coord| {
                        coord.as_array().and_then(|arr| {
                            if arr.len() >= 2 {
                                Some(LatLng::new(
                                    arr[1].as_f64().unwrap_or(0.0),
                                    arr[0].as_f64().unwrap_or(0.0),
                                ))
                            } else {
                                None
                            }
                        })
                    })
                    .collect();

                if !points.is_empty() {
                    lanes.push(points);
                }
            }
        } else if feature.geometry.type_ == "MultiLineString" {
            if let Some(multi_coords) = feature.geometry.coordinates.as_array() {
                for line_coords in multi_coords {
                    if let Some(coords) = line_coords.as_array() {
                        let points: Vec<LatLng> = coords
                            .iter()
                            .filter_map(|coord| {
                                coord.as_array().and_then(|arr| {
                                    if arr.len() >= 2 {
                                        Some(LatLng::new(
                                            arr[1].as_f64().unwrap_or(0.0),
                                            arr[0].as_f64().unwrap_or(0.0),
                                        ))
                                    } else {
                                        None
                                    }
                                })
                            })
                            .collect();

                        if !points.is_empty() {
                            lanes.push(points);
                        }
                    }
                }
            }
        }
    }

    Ok(lanes)
}

async fn start_geolocation_tracking(mut location: Signal<Option<LatLng>>) -> Result<(), String> {
    let window = web_sys::window().ok_or("No window object")?;
    let navigator = window.navigator();
    let geolocation = navigator.geolocation().map_err(|_| "Geolocation not available")?;

    let success_callback = Closure::wrap(Box::new(move |position: Position| {
        let coords = position.coords();
        let lat = coords.latitude();
        let lng = coords.longitude();
        location.set(Some(LatLng::new(lat, lng)));
    }) as Box<dyn FnMut(Position)>);

    let error_callback = Closure::wrap(Box::new(move |_err: PositionError| {
        web_sys::console::log_1(&"Geolocation error".into());
    }) as Box<dyn FnMut(PositionError)>);

    // Watch position continuously
    geolocation
        .watch_position_with_error_callback(
            success_callback.as_ref().unchecked_ref(),
            Some(error_callback.as_ref().unchecked_ref()),
        )
        .map_err(|_| "Failed to watch position")?;

    success_callback.forget();
    error_callback.forget();

    Ok(())
}
