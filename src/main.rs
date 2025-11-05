use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

// Static assets using Dioxus asset macro
const BIKE_LANES_URL: Asset = asset!("/assets/carriles-bici.geojson");
const STYLES_CSS: Asset = asset!("/assets/styles.css");

// JavaScript assets
const ERROR_HANDLER_JS: Asset = asset!("/assets/error-handler.js");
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
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let bike_lanes = use_signal(Vec::<BikeLane>::new);
    let user_location = use_signal(|| None::<LatLng>);
    let loading = use_signal(|| true);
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

    // Controls no longer collapse when modals open

    rsx! {
        // Add viewport meta tag with viewport-fit for Safari safe areas
        document::Meta {
            name: "viewport",
            content: "width=device-width, initial-scale=1.0, viewport-fit=cover"
        }

        // Load CSS stylesheet using asset macro
        document::Stylesheet { href: STYLES_CSS }

        // Load JavaScript files using asset macro (error handler first)
        document::Script { src: ERROR_HANDLER_JS }
        document::Script { src: DRAW_BIKE_LANES_JS }
        document::Script { src: SEARCH_JS }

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
    mut error_msg: Signal<Option<String>>,
    user_location: Signal<Option<LatLng>>,
) {
    use gloo_timers::future::TimeoutFuture;
    use js_sys;

    web_sys::console::log_1(&"🚀 Initializing map...".into());

    // Fetch bike lanes data first
    match web_fetch_bike_lanes().await {
        Ok(lanes) => {
            web_sys::console::log_1(&format!("✅ Loaded {} bike lanes", lanes.len()).into());
            bike_lanes.set(lanes);
            // Set loading to false so the map container gets rendered
            loading.set(false);
        }
        Err(e) => {
            let err_msg = format!("Error loading bike lanes: {}", e);
            web_sys::console::error_1(&err_msg.clone().into());
            error_msg.set(Some(err_msg));
            loading.set(false);
            return;
        }
    }

    // Wait for DOM to render the map container
    TimeoutFuture::new(100).await;

    let window = web_sys::window().expect("no global window exists");

    // Initialize the MapLibre map (now that the container exists)
    web_sys::console::log_1(&"📍 Initializing MapLibre...".into());
    let map_result =
        js_sys::Reflect::get(&window, &"initMalagaBikeMap".into()).and_then(|init_fn| {
            let args = js_sys::Array::new();
            args.push(&"map-container".into());
            js_sys::Reflect::apply(&init_fn.into(), &window, &args)
        });

    if let Err(e) = map_result {
        web_sys::console::error_1(&format!("❌ Failed to initialize map: {:?}", e).into());
    }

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
    web_sys::console::log_1(&"📍 Starting geolocation tracking...".into());
    if let Err(e) = web_start_geolocation_tracking(user_location).await {
        let err_msg = format!("Geolocation error: {}", e);
        web_sys::console::warn_1(&err_msg.clone().into());
        error_msg.set(Some(err_msg));
    }
}

async fn web_fetch_bike_lanes() -> Result<Vec<BikeLane>, String> {
    use gloo_net::http::Request;

    web_sys::console::log_1(&"🔄 Fetching bike lanes data...".into());

    let response = Request::get(&BIKE_LANES_URL.to_string())
        .send()
        .await
        .map_err(|e| {
            let err_msg = format!("Failed to fetch: {}", e);
            web_sys::console::error_1(&err_msg.clone().into());
            err_msg
        })?;

    web_sys::console::log_1(
        &format!(
            "✅ Fetch response: {} {}",
            response.status(),
            response.status_text()
        )
        .into(),
    );

    let geojson: GeoJsonFeatureCollection = response.json().await.map_err(|e| {
        let err_msg = format!("Failed to parse JSON: {}", e);
        web_sys::console::error_1(&err_msg.clone().into());
        err_msg
    })?;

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
