use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

const MALAGA_CENTER: (f64, f64) = (36.7213, -4.4214);
const BIKE_LANES_URL: &str = "/carriles-bici.geojson";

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
    name: String,
    street_name: String,
    length_meters: f64,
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
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut bike_lanes = use_signal(|| Vec::<BikeLane>::new());
    let user_location = use_signal(|| None::<LatLng>);
    let loading = use_signal(|| true);
    let error_msg = use_signal(|| None::<String>);
    let mut show_list = use_signal(|| false);
    let mut show_search = use_signal(|| false);
    let mut search_query = use_signal(|| String::new());
    let mut active_button = use_signal(|| 0); // Track active button (0 = none, 1 or 2)
    let mut previous_button = use_signal(|| 0); // Track previous button for animations

    // Initialize map and load bike lanes
    use_effect(move || {
        spawn(async move {
            web_init_map(bike_lanes, loading, error_msg, user_location).await;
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

    // Collapse/expand controls when modal opens/closes
    use_effect(move || {
        let is_modal_open = show_list() || show_search();
        web_set_controls_collapsed(is_modal_open);
    });

    rsx! {
        div {
            id: "app-container",
            style: "width: 100vw; height: 100vh; position: relative;",

            // Loading indicator
            if loading() {
                div {
                    id: "loading-indicator",
                    class: "loading-state",
                    style: "width: 100%; height: 100%; display: flex; align-items: center; justify-content: center; font-size: 1.2rem;",
                    "Loading bike lanes data..."
                }
            } else {
                // Map container (MapLibre will be initialized here via JavaScript)
                div {
                    id: "map-container",
                    style: "width: 100%; height: 100%; position: absolute; top: 0; left: 0;",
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
                            src: "/nav.svg",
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
                            src: "/route.svg",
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

fn focus_on_user_location() {
    use js_sys;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"focusOnUserLocation".into()).and_then(|focus_fn| {
        js_sys::Reflect::apply(&focus_fn.into(), &window, &js_sys::Array::new())
    });
}

// Web platform implementation using MapLibre GL JS via JavaScript
async fn web_init_map(
    mut bike_lanes: Signal<Vec<BikeLane>>,
    mut loading: Signal<bool>,
    mut error_msg: Signal<Option<String>>,
    mut user_location: Signal<Option<LatLng>>,
) {
    use gloo_timers::future::TimeoutFuture;
    use js_sys;
    use wasm_bindgen::prelude::*;
    use web_sys::{Position, PositionError};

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
        args.push(&"/carriles-bici.geojson".into());
        js_sys::Reflect::apply(&draw_fn.into(), &window, &args)
    });

    // Start geolocation tracking
    if let Err(e) = web_start_geolocation_tracking(user_location).await {
        error_msg.set(Some(format!("Geolocation error: {}", e)));
    }
}

async fn web_fetch_bike_lanes() -> Result<Vec<BikeLane>, String> {
    use gloo_net::http::Request;

    let response = Request::get(BIKE_LANES_URL)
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

    Ok(lanes)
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

fn web_set_controls_collapsed(collapsed: bool) {
    use js_sys;
    use wasm_bindgen::JsValue;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"setControlsCollapsed".into()).and_then(|collapse_fn| {
        let args = js_sys::Array::new();
        args.push(&JsValue::from_bool(collapsed));
        js_sys::Reflect::apply(&collapse_fn.into(), &window, &args)
    });
}

// Desktop platform implementation
// Note: For now, desktop will use the same webview approach with MapLibre GL JS
// In the future, this can be replaced with native MapLibre bindings
#[cfg(feature = "desktop")]
async fn desktop_init_map(
    mut bike_lanes: Signal<Vec<Vec<LatLng>>>,
    mut loading: Signal<bool>,
    mut error_msg: Signal<Option<String>>,
) {
    use tokio::time::{sleep, Duration};

    // Wait for webview to be ready
    sleep(Duration::from_millis(500)).await;

    // For desktop, we use Dioxus desktop which provides a webview
    // The webview will load the same HTML/JS as the web version
    // So we can use the same JavaScript MapLibre GL JS integration

    // Fetch bike lanes data
    match desktop_fetch_bike_lanes().await {
        Ok(lanes) => {
            bike_lanes.set(lanes);
            loading.set(false);
        }
        Err(e) => {
            error_msg.set(Some(format!("Error loading bike lanes: {}", e)));
            loading.set(false);
        }
    }
}

#[cfg(feature = "desktop")]
async fn desktop_fetch_bike_lanes() -> Result<Vec<Vec<LatLng>>, String> {
    // For desktop, we'll need to read the GeoJSON file from disk or fetch from URL
    // For now, let's use reqwest to fetch it
    let response = reqwest::get(format!("http://localhost:8080{}", BIKE_LANES_URL))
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
                            lanes.push(points);
                        }
                    }
                }
            }
        }
    }

    Ok(lanes)
}
