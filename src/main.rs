// Allow dead code for original App implementation (currently using WebGL demo)
#![allow(dead_code)]

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

mod map_data;
mod webgl_demo;
mod webgl_map_component;
mod webgl_renderer;

use webgl_demo::WebGLDemo;

// Static assets using Dioxus asset macro
const BIKE_LANES_URL: Asset = asset!("/assets/carriles-bici.geojson");
const STYLES_CSS: Asset = asset!("/assets/styles.css");

// JavaScript assets
const TURF_BUNDLE_JS: Asset = asset!("/assets/turf-bundle.js");
const SEARCH_JS: Asset = asset!("/assets/search.js");
const DRAW_BIKE_LANES_JS: Asset = asset!("/assets/draw-bike-lanes.js");

// Icon assets used in Rust components
const ICON_NAV: Asset = asset!("/assets/nav.svg");
const ICON_ROUTE: Asset = asset!("/assets/route.svg");

// Icon assets used in JavaScript files (draw-bike-lanes.js, search.js)
const ICON_PLUS: Asset = asset!("/assets/plus.svg");
const ICON_MINUS: Asset = asset!("/assets/minus.svg");
const ICON_LOCATION: Asset = asset!("/assets/location.svg");
const ICON_ERASER: Asset = asset!("/assets/eraser.svg");
const ICON_DIRECTION: Asset = asset!("/assets/direction.svg");
const ICON_COMPASS: Asset = asset!("/assets/compass.svg");
const ICON_BICYCLE: Asset = asset!("/assets/bicycle.svg");
const ICON_PIN: Asset = asset!("/assets/pin.svg");

#[derive(Debug, Clone, Copy)]
struct LatLng {
    lat: f64,
    lng: f64,
}

impl LatLng {
    fn new(lat: f64, lng: f64) -> Self {
        Self { lat, lng }
    }

    // Calculate distance to another point using Haversine formula (returns meters)
    fn distance_to(&self, other: &LatLng) -> f64 {
        const EARTH_RADIUS_M: f64 = 6371000.0; // Earth's radius in meters

        let lat1_rad = self.lat.to_radians();
        let lat2_rad = other.lat.to_radians();
        let delta_lat = (other.lat - self.lat).to_radians();
        let delta_lng = (other.lng - self.lng).to_radians();

        let a = (delta_lat / 2.0).sin().powi(2)
            + lat1_rad.cos() * lat2_rad.cos() * (delta_lng / 2.0).sin().powi(2);
        let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

        EARTH_RADIUS_M * c
    }
}

#[derive(Debug, Clone)]
struct BikeLane {
    #[allow(dead_code)]
    name: String,
    street_name: String,
    length_meters: f64,
    #[allow(dead_code)]
    coordinates: Vec<LatLng>,
}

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
    // Launch WebGL demo with custom minimal renderer
    dioxus::launch(WebGLDemo);

    // Original app with MapLibre (commented out)
    // dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let bike_lanes = use_signal(Vec::<BikeLane>::new);
    let user_location = use_signal(|| None::<LatLng>);
    let loading = use_signal(|| true);
    let map_load_timeout = use_signal(|| false);
    let error_msg = use_signal(|| None::<String>);
    let mut show_list = use_signal(|| false);
    let mut show_search = use_signal(|| false);
    let mut search_query = use_signal(String::new);
    let mut active_button = use_signal(|| 0); // Track active button (0 = none, 1 or 2)
    let mut previous_button = use_signal(|| 0); // Track previous button for animations

    // Initialize map and load bike lanes
    use_effect(move || {
        // Set up asset paths for JavaScript to use
        web_setup_asset_paths();

        spawn(async move {
            web_init_map(
                bike_lanes,
                loading,
                map_load_timeout,
                error_msg,
                user_location,
            )
            .await;
        });
    });

    // Update user marker when location changes
    use_effect(move || {
        if let Some(loc) = user_location() {
            web_update_user_marker(loc);
        }
    });

    // Handle search query changes
    use_effect(move || {
        let query = search_query();
        if show_search() {
            web_search_places(&query);
        }
    });

    // Controls no longer collapse when modals open

    rsx! {
        // Add viewport meta tag with viewport-fit for Safari safe areas
        document::Meta {
            name: "viewport",
            content: "width=device-width, initial-scale=1.0, viewport-fit=cover"
        }

        // Load CSS stylesheet using asset macro
        document::Stylesheet { href: STYLES_CSS }

        // Load JavaScript files using asset macro (order matters: turf must load first)
        document::Script { src: TURF_BUNDLE_JS }
        document::Script { src: DRAW_BIKE_LANES_JS }
        document::Script { src: SEARCH_JS }

        div {
            id: "app-container",
            style: "width: 100vw; height: 100vh; position: fixed; top: 0; left: 0; right: 0; bottom: 0;",

            // Loading indicator
            if loading() {
                div {
                    id: "loading-indicator",
                    class: "loading-container",
                    style: "width: 100%; height: 100%; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 20px;",

                    // Spinner
                    div {
                        class: "loading-spinner"
                    }

                    // Loading text
                    div {
                        class: "loading-text",
                        if map_load_timeout() {
                            "Map is taking longer than expected..."
                        } else {
                            "Loading bike lanes data..."
                        }
                    }

                    // Reload button (only shown after timeout)
                    if map_load_timeout() {
                        button {
                            class: "reload-button",
                            onclick: move |_| {
                                // Reload the page
                                if let Some(window) = web_sys::window() {
                                    let _ = window.location().reload();
                                }
                            },
                            "Reload Map"
                        }
                    }
                }
            } else {
                // Map container (MapLibre will be initialized here via JavaScript)
                div {
                    id: "map-container",
                    style: "width: 100%; height: 100%; position: fixed; top: 0; left: 0; right: 0; bottom: 0;",
                }

                // iPhone-style dock
                div {
                    id: "dock-container",
                    "data-active": "{active_button()}",
                    "data-previous": "{previous_button()}",
                    button {
                        id: "nav-button",
                        class: "dock-button",
                        "data-active": if active_button() == 1 { "true" } else { "false" },
                        onclick: move |_| {
                            previous_button.set(active_button());
                            active_button.set(1);
                            show_list.set(false);
                            show_search.set(!show_search());
                        },
                        img {
                            src: ICON_NAV,
                            alt: "Navigate",
                            class: "dock-icon",
                        }
                    }
                    button {
                        id: "drawer-button",
                        class: "dock-button",
                        "data-active": if active_button() == 2 { "true" } else { "false" },
                        onclick: move |_| {
                            previous_button.set(active_button());
                            active_button.set(2);
                            show_search.set(false);
                            show_list.set(!show_list());
                        },
                        img {
                            src: ICON_ROUTE,
                            alt: "Routes",
                            class: "dock-icon",
                        }
                    }
                }

                // Bike Lanes Modal
                if show_list() {
                    // Modal overlay background
                    div {
                        id: "modal-overlay",
                        onclick: move |_| {
                            show_list.set(false);
                            active_button.set(0);
                        },
                    }
                    div {
                        class: "bike-lanes-modal",
                        onclick: move |evt| {
                            evt.stop_propagation();
                        },

                        // Modal header
                        div {
                            class: "modal-header",
                            h3 {
                                "Bike Lanes"
                            }
                            p {
                                "{bike_lanes().len()} lanes in Málaga"
                            }
                        }

                        // Lane list
                        div {
                            class: "scroll-area",
                            style: "display: flex; flex-direction: column; padding: 12px 16px;",
                            for (index , lane) in bike_lanes().iter().enumerate() {
                                button {
                                    key: "{index}",
                                    class: "bike-lane-item",
                                    style: "text-align: left; border: none; width: 100%;",
                                    onclick: move |_| {
                                        let lane_index = index;
                                        focus_on_lane(lane_index);
                                        show_list.set(false);
                                    },
                                    div {
                                        class: "lane-name",
                                        "{lane.street_name}"
                                    }
                                    div {
                                        class: "lane-length",
                                        {
                                            if lane.length_meters >= 1000.0 {
                                                format!("📏 {:.2} km", lane.length_meters / 1000.0)
                                            } else {
                                                format!("📏 {:.0} m", lane.length_meters)
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Search Modal
                if show_search() {
                    // Modal overlay background
                    div {
                        id: "modal-overlay",
                        onclick: move |_| {
                            show_search.set(false);
                            active_button.set(0);
                        },
                    }
                    div {
                        class: "bike-lanes-modal",
                        onclick: move |evt| {
                            evt.stop_propagation();
                        },

                        // Modal header
                        div {
                            class: "modal-header",
                            h3 {
                                "Search Destination"
                            }
                            p {
                                "Find places in Málaga"
                            }
                        }

                        // Search content
                        div {
                            class: "scroll-area",
                            style: "padding: 12px 16px;",

                            // Search input
                            div {
                                style: "margin-bottom: 12px;",
                                input {
                                    id: "search-input",
                                    r#type: "text",
                                    class: "search-input",
                                    placeholder: "Search for a place...",
                                    value: "{search_query()}",
                                    oninput: move |evt| {
                                        search_query.set(evt.value().clone());
                                    },
                                }
                            }

                            // Search results container
                            div {
                                id: "search-results",
                                class: "search-results",
                            }
                        }
                    }
                }

                // Error message overlay
                if let Some(err) = error_msg() {
                    div {
                        id: "error-message",
                        class: "error-state",
                        style: "position: absolute; top: 10px; right: 10px; z-index: 1001; max-width: 300px;",
                        "⚠️ {err}"
                    }
                }
            }
        }
    }
}

fn focus_on_lane(lane_index: usize) {
    use js_sys;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"focusOnLane".into()).and_then(|focus_fn| {
        let args = js_sys::Array::new();
        args.push(&(lane_index as f64).into());
        js_sys::Reflect::apply(&focus_fn.into(), &window, &args)
    });
}

// Set up asset paths as global variables for JavaScript to use
fn web_setup_asset_paths() {
    use wasm_bindgen::JsValue;

    let window = web_sys::window().expect("no global window exists");

    // Create an assetPaths object on the window
    let asset_paths = js_sys::Object::new();

    // Set all icon paths
    let _ = js_sys::Reflect::set(
        &asset_paths,
        &"plus".into(),
        &JsValue::from_str(&ICON_PLUS.to_string()),
    );
    let _ = js_sys::Reflect::set(
        &asset_paths,
        &"minus".into(),
        &JsValue::from_str(&ICON_MINUS.to_string()),
    );
    let _ = js_sys::Reflect::set(
        &asset_paths,
        &"location".into(),
        &JsValue::from_str(&ICON_LOCATION.to_string()),
    );
    let _ = js_sys::Reflect::set(
        &asset_paths,
        &"eraser".into(),
        &JsValue::from_str(&ICON_ERASER.to_string()),
    );
    let _ = js_sys::Reflect::set(
        &asset_paths,
        &"direction".into(),
        &JsValue::from_str(&ICON_DIRECTION.to_string()),
    );
    let _ = js_sys::Reflect::set(
        &asset_paths,
        &"compass".into(),
        &JsValue::from_str(&ICON_COMPASS.to_string()),
    );
    let _ = js_sys::Reflect::set(
        &asset_paths,
        &"bicycle".into(),
        &JsValue::from_str(&ICON_BICYCLE.to_string()),
    );
    let _ = js_sys::Reflect::set(
        &asset_paths,
        &"pin".into(),
        &JsValue::from_str(&ICON_PIN.to_string()),
    );

    // Attach to window
    let _ = js_sys::Reflect::set(&window, &"assetPaths".into(), &asset_paths);
}

// Web platform implementation using MapLibre GL JS via JavaScript
async fn web_init_map(
    mut bike_lanes: Signal<Vec<BikeLane>>,
    mut loading: Signal<bool>,
    mut map_load_timeout: Signal<bool>,
    mut error_msg: Signal<Option<String>>,
    user_location: Signal<Option<LatLng>>,
) {
    use gloo_timers::future::TimeoutFuture;
    use js_sys;

    // Start a timeout task that will trigger after 3 seconds
    spawn(async move {
        TimeoutFuture::new(3000).await;
        // If still loading after 3 seconds, set timeout flag
        if loading() {
            map_load_timeout.set(true);
        }
    });

    // Fetch bike lanes data first
    match web_fetch_bike_lanes().await {
        Ok(lanes) => {
            bike_lanes.set(lanes);
            // Set loading to false so the map container gets rendered
            loading.set(false);
        }
        Err(e) => {
            error_msg.set(Some(format!("Error loading bike lanes: {}", e)));
            loading.set(false);
            return;
        }
    }

    // Wait for DOM to render the map container
    TimeoutFuture::new(100).await;

    let window = web_sys::window().expect("no global window exists");

    // Initialize the MapLibre map (now that the container exists)
    let _ = js_sys::Reflect::get(&window, &"initMalagaBikeMap".into()).and_then(|init_fn| {
        let args = js_sys::Array::new();
        args.push(&"map-container".into());
        js_sys::Reflect::apply(&init_fn.into(), &window, &args)
    });

    // Wait for map to initialize
    TimeoutFuture::new(500).await;

    // Draw bike lanes on map
    let _ = js_sys::Reflect::get(&window, &"drawBikeLanes".into()).and_then(|draw_fn| {
        let args = js_sys::Array::new();
        args.push(&"map-container".into());
        args.push(&BIKE_LANES_URL.to_string().into());
        js_sys::Reflect::apply(&draw_fn.into(), &window, &args)
    });

    // Start geolocation tracking
    if let Err(e) = web_start_geolocation_tracking(user_location).await {
        error_msg.set(Some(format!("Geolocation error: {}", e)));
    }
}

async fn web_fetch_bike_lanes() -> Result<Vec<BikeLane>, String> {
    use gloo_net::http::Request;
    use std::collections::HashMap;

    let response = Request::get(&BIKE_LANES_URL.to_string())
        .send()
        .await
        .map_err(|e| format!("Failed to fetch: {}", e))?;

    let geojson: GeoJsonFeatureCollection = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse JSON: {}", e))?;

    let mut lanes = Vec::new();

    for feature in geojson.features {
        // Extract lane name from properties
        let name = feature
            .properties
            .get("NOMBRE")
            .and_then(|v| v.as_str())
            .unwrap_or("Unnamed Lane")
            .to_string();

        // Extract street name (DESCRIPCION)
        let street_name = feature
            .properties
            .get("DESCRIPCION")
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown Street")
            .to_string();

        if feature.geometry.type_ == "LineString" {
            if let Some(coords) = feature.geometry.coordinates.as_array() {
                let points: Vec<LatLng> = coords
                    .iter()
                    .filter_map(|coord| {
                        coord.as_array().and_then(|arr| {
                            if arr.len() >= 2 {
                                // GeoJSON format: [lng, lat]
                                let lng = arr[0].as_f64().unwrap_or(0.0);
                                let lat = arr[1].as_f64().unwrap_or(0.0);
                                Some(LatLng::new(lat, lng))
                            } else {
                                None
                            }
                        })
                    })
                    .collect();

                if !points.is_empty() {
                    // Calculate length from coordinates
                    let length_meters = points
                        .windows(2)
                        .map(|window| window[0].distance_to(&window[1]))
                        .sum();

                    lanes.push(BikeLane {
                        name: name.clone(),
                        street_name: street_name.clone(),
                        length_meters,
                        coordinates: points,
                    });
                }
            }
        } else if feature.geometry.type_ == "MultiLineString" {
            if let Some(multi_coords) = feature.geometry.coordinates.as_array() {
                // For MultiLineString, we'll treat each line as a separate lane
                for (line_index, line_coords) in multi_coords.iter().enumerate() {
                    if let Some(coords) = line_coords.as_array() {
                        let points: Vec<LatLng> = coords
                            .iter()
                            .filter_map(|coord| {
                                coord.as_array().and_then(|arr| {
                                    if arr.len() >= 2 {
                                        // GeoJSON format: [lng, lat]
                                        let lng = arr[0].as_f64().unwrap_or(0.0);
                                        let lat = arr[1].as_f64().unwrap_or(0.0);
                                        Some(LatLng::new(lat, lng))
                                    } else {
                                        None
                                    }
                                })
                            })
                            .collect();

                        if !points.is_empty() {
                            // Calculate length from coordinates
                            let length_meters = points
                                .windows(2)
                                .map(|window| window[0].distance_to(&window[1]))
                                .sum();

                            lanes.push(BikeLane {
                                name: format!("{} ({})", name, line_index + 1),
                                street_name: street_name.clone(),
                                length_meters,
                                coordinates: points,
                            });
                        }
                    }
                }
            }
        }
    }

    // Merge lanes with the same street name (descripción)
    let mut merged_lanes: HashMap<String, BikeLane> = HashMap::new();

    for lane in lanes {
        merged_lanes
            .entry(lane.street_name.clone())
            .and_modify(|existing| {
                // Add the length to the existing lane
                existing.length_meters += lane.length_meters;
            })
            .or_insert(lane);
    }

    // Convert HashMap back to Vec and sort by street name
    let mut result: Vec<BikeLane> = merged_lanes.into_values().collect();
    result.sort_by(|a, b| a.street_name.cmp(&b.street_name));

    Ok(result)
}

async fn web_start_geolocation_tracking(
    mut location: Signal<Option<LatLng>>,
) -> Result<(), String> {
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;
    use web_sys::{Position, PositionError};

    let window = web_sys::window().ok_or("No window object")?;
    let navigator = window.navigator();
    let geolocation = navigator
        .geolocation()
        .map_err(|_| "Geolocation not available")?;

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

fn web_update_user_marker(loc: LatLng) {
    use js_sys;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"updateUserMarker".into()).and_then(|update_fn| {
        let args = js_sys::Array::new();
        args.push(&"map-container".into());
        args.push(&loc.lat.into());
        args.push(&loc.lng.into());
        js_sys::Reflect::apply(&update_fn.into(), &window, &args)
    });
}

fn web_search_places(query: &str) {
    use js_sys;
    use wasm_bindgen::JsValue;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"searchPlaces".into()).and_then(|search_fn| {
        let args = js_sys::Array::new();
        args.push(&JsValue::from_str(query));
        js_sys::Reflect::apply(&search_fn.into(), &window, &args)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_latlng_new() {
        let point = LatLng::new(36.7213, -4.4214);
        assert_eq!(point.lat, 36.7213);
        assert_eq!(point.lng, -4.4214);
    }

    #[test]
    fn test_latlng_distance_same_point() {
        let point1 = LatLng::new(36.7213, -4.4214);
        let point2 = LatLng::new(36.7213, -4.4214);
        let distance = point1.distance_to(&point2);

        // Distance between identical points should be approximately 0
        assert!(
            distance < 0.01,
            "Distance should be near zero, got {}",
            distance
        );
    }

    #[test]
    fn test_latlng_distance_calculation() {
        // Test distance between two known points in Málaga
        // Plaza de la Constitución to Málaga Cathedral (roughly 200 meters)
        let plaza = LatLng::new(36.7213, -4.4214);
        let cathedral = LatLng::new(36.7201, -4.4183);
        let distance = plaza.distance_to(&cathedral);

        // Expected distance is approximately 280-300 meters
        assert!(
            distance > 250.0 && distance < 350.0,
            "Distance should be around 280-300m, got {}",
            distance
        );
    }

    #[test]
    fn test_latlng_distance_longer() {
        // Test distance between Málaga city center and Málaga airport (roughly 9 km)
        let center = LatLng::new(36.7213, -4.4214);
        let airport = LatLng::new(36.6749, -4.4990);
        let distance = center.distance_to(&airport);

        // Expected distance is approximately 8-10 km
        assert!(
            distance > 7000.0 && distance < 11000.0,
            "Distance should be around 8-10 km, got {} meters",
            distance
        );
    }

    #[test]
    fn test_latlng_distance_symmetry() {
        // Distance from A to B should equal distance from B to A
        let point_a = LatLng::new(36.7213, -4.4214);
        let point_b = LatLng::new(36.7201, -4.4183);

        let distance_ab = point_a.distance_to(&point_b);
        let distance_ba = point_b.distance_to(&point_a);

        // Allow for small floating-point differences
        assert!(
            (distance_ab - distance_ba).abs() < 0.001,
            "Distance should be symmetric: {} vs {}",
            distance_ab,
            distance_ba
        );
    }

    #[test]
    fn test_latlng_distance_equator() {
        // Test distance calculation at the equator
        let point1 = LatLng::new(0.0, 0.0);
        let point2 = LatLng::new(0.0, 1.0);
        let distance = point1.distance_to(&point2);

        // At the equator, 1 degree longitude ≈ 111.32 km
        assert!(
            distance > 110000.0 && distance < 112000.0,
            "Distance at equator should be around 111 km, got {} meters",
            distance
        );
    }

    #[test]
    fn test_latlng_distance_north_pole_area() {
        // Test distance calculation near the north pole
        let point1 = LatLng::new(89.0, 0.0);
        let point2 = LatLng::new(89.0, 90.0);
        let distance = point1.distance_to(&point2);

        // Near the pole, longitude differences result in smaller distances
        assert!(
            distance > 0.0 && distance < 200000.0,
            "Distance near pole should be positive but less than at equator, got {} meters",
            distance
        );
    }

    #[test]
    fn test_bike_lane_creation() {
        let coords = vec![LatLng::new(36.7213, -4.4214), LatLng::new(36.7201, -4.4183)];

        let lane = BikeLane {
            name: "Test Lane".to_string(),
            street_name: "Test Street".to_string(),
            length_meters: 280.0,
            coordinates: coords.clone(),
        };

        assert_eq!(lane.name, "Test Lane");
        assert_eq!(lane.street_name, "Test Street");
        assert_eq!(lane.length_meters, 280.0);
        assert_eq!(lane.coordinates.len(), 2);
    }

    #[test]
    fn test_geojson_feature_collection_deserialization() {
        let json = r#"{
            "type": "FeatureCollection",
            "features": []
        }"#;

        let result: Result<GeoJsonFeatureCollection, _> = serde_json::from_str(json);
        assert!(result.is_ok(), "Should deserialize empty FeatureCollection");

        let collection = result.unwrap();
        assert_eq!(collection.type_, "FeatureCollection");
        assert_eq!(collection.features.len(), 0);
    }

    #[test]
    fn test_geojson_feature_deserialization() {
        let json = r#"{
            "type": "Feature",
            "properties": {
                "NOMBRE": "Test Lane",
                "DESCRIPCION": "Test Street"
            },
            "geometry": {
                "type": "LineString",
                "coordinates": [[1.0, 2.0], [3.0, 4.0]]
            }
        }"#;

        let result: Result<GeoJsonFeature, _> = serde_json::from_str(json);
        assert!(result.is_ok(), "Should deserialize Feature");

        let feature = result.unwrap();
        assert_eq!(feature.type_, "Feature");
        assert_eq!(feature.geometry.type_, "LineString");
        assert_eq!(
            feature.properties.get("NOMBRE").and_then(|v| v.as_str()),
            Some("Test Lane")
        );
    }

    #[test]
    fn test_geojson_linestring_geometry() {
        let json = r#"{
            "type": "LineString",
            "coordinates": [[1.0, 2.0], [3.0, 4.0]]
        }"#;

        let result: Result<GeoJsonGeometry, _> = serde_json::from_str(json);
        assert!(result.is_ok(), "Should deserialize LineString geometry");

        let geometry = result.unwrap();
        assert_eq!(geometry.type_, "LineString");

        let coords = geometry.coordinates.as_array().unwrap();
        assert_eq!(coords.len(), 2);
    }

    #[test]
    fn test_geojson_multilinestring_geometry() {
        let json = r#"{
            "type": "MultiLineString",
            "coordinates": [
                [[1.0, 2.0], [3.0, 4.0]],
                [[5.0, 6.0], [7.0, 8.0]]
            ]
        }"#;

        let result: Result<GeoJsonGeometry, _> = serde_json::from_str(json);
        assert!(
            result.is_ok(),
            "Should deserialize MultiLineString geometry"
        );

        let geometry = result.unwrap();
        assert_eq!(geometry.type_, "MultiLineString");

        let coords = geometry.coordinates.as_array().unwrap();
        assert_eq!(coords.len(), 2);
    }

    #[test]
    fn test_latlng_copy_trait() {
        let point1 = LatLng::new(36.7213, -4.4214);
        let point2 = point1; // This should copy, not move

        // Both should be usable
        assert_eq!(point1.lat, 36.7213);
        assert_eq!(point2.lat, 36.7213);
    }

    #[test]
    fn test_latlng_debug_trait() {
        let point = LatLng::new(36.7213, -4.4214);
        let debug_str = format!("{:?}", point);

        // Should contain both lat and lng values
        assert!(debug_str.contains("36.7213"));
        assert!(debug_str.contains("-4.4214"));
    }

    #[test]
    fn test_bike_lane_clone() {
        let coords = vec![LatLng::new(36.7213, -4.4214)];
        let lane1 = BikeLane {
            name: "Test".to_string(),
            street_name: "Street".to_string(),
            length_meters: 100.0,
            coordinates: coords,
        };

        let lane2 = lane1.clone();
        assert_eq!(lane1.name, lane2.name);
        assert_eq!(lane1.street_name, lane2.street_name);
        assert_eq!(lane1.length_meters, lane2.length_meters);
    }

    #[test]
    fn test_haversine_formula_precision() {
        // Test with known distance: London to Paris
        // London: 51.5074° N, 0.1278° W
        // Paris: 48.8566° N, 2.3522° E
        // Known distance: approximately 344 km
        let london = LatLng::new(51.5074, -0.1278);
        let paris = LatLng::new(48.8566, 2.3522);
        let distance = london.distance_to(&paris);

        // Allow 5% margin of error due to Earth not being a perfect sphere
        let expected = 344000.0; // meters
        let margin = expected * 0.05;
        assert!(
            (distance - expected).abs() < margin,
            "Distance should be around 344 km, got {} meters ({}% off)",
            distance,
            ((distance - expected).abs() / expected * 100.0)
        );
    }

    #[test]
    fn test_distance_calculation_with_negative_coordinates() {
        // Test with negative latitude and longitude
        let point1 = LatLng::new(-33.8688, 151.2093); // Sydney
        let point2 = LatLng::new(-34.6037, -58.3816); // Buenos Aires
        let distance = point1.distance_to(&point2);

        // Distance should be very large (intercontinental)
        assert!(
            distance > 10000000.0,
            "Distance should be over 10,000 km, got {} meters",
            distance
        );
    }

    #[test]
    fn test_small_distance_precision() {
        // Test very small distances (meters apart)
        let point1 = LatLng::new(36.72130, -4.42140);
        let point2 = LatLng::new(36.72131, -4.42141);
        let distance = point1.distance_to(&point2);

        // Should be just a few meters
        assert!(
            distance < 20.0 && distance > 0.1,
            "Small distance should be a few meters, got {} meters",
            distance
        );
    }
}
