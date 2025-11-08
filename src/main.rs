use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

// Static assets using Dioxus asset macro
const BIKE_LANES_URL: Asset = asset!("/assets/carriles-bici.geojson");
const STYLES_CSS: Asset = asset!("/assets/styles.css");

// JavaScript assets
const TURF_BUNDLE_JS: Asset = asset!("/assets/turf-bundle.js");
const SEARCH_JS: Asset = asset!("/assets/search.js");
const DRAW_BIKE_LANES_JS: Asset = asset!("/assets/draw-bike-lanes.js");
const ROUTE_TRACKING_JS: Asset = asset!("/assets/route-tracking.js");
const ROUTE_HISTORY_UI_JS: Asset = asset!("/assets/route-history-ui.js");

// Icon assets used in Rust components
const ICON_NAV: Asset = asset!("/assets/nav.svg");
const ICON_ROUTE: Asset = asset!("/assets/route.svg");
// const ICON_RECORD: Asset = asset!("/assets/record.svg"); // Removed - no longer used
const ICON_STOP: Asset = asset!("/assets/stop.svg");
const ICON_HISTORY: Asset = asset!("/assets/history.svg");

// Icon assets used in JavaScript files (draw-bike-lanes.js, search.js)
const ICON_PLUS: Asset = asset!("/assets/plus.svg");
const ICON_MINUS: Asset = asset!("/assets/minus.svg");
const ICON_LOCATION: Asset = asset!("/assets/location.svg");
const ICON_ERASER: Asset = asset!("/assets/eraser.svg");
const ICON_DIRECTION: Asset = asset!("/assets/direction.svg");
const ICON_COMPASS: Asset = asset!("/assets/compass.svg");
const ICON_BICYCLE: Asset = asset!("/assets/bicycle.svg");
const ICON_PIN: Asset = asset!("/assets/pin.svg");
const ICON_SPEEDOMETER: Asset = asset!("/assets/speedometer.svg");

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
struct RouteInfo {
    distance: f64,
    duration_minutes: f64,
    #[serde(skip)]
    #[allow(dead_code)]
    lanes: Vec<String>,
}

#[derive(Debug, Clone)]
struct RoutingLocation {
    address: String,
    lat: f64,
    lng: f64,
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
    let user_speed = use_signal(|| None::<f64>); // Speed in meters per second
    let loading = use_signal(|| true);
    let map_load_timeout = use_signal(|| false);
    let error_msg = use_signal(|| None::<String>);
    let mut show_list = use_signal(|| false);
    let mut show_search = use_signal(|| false);
    let mut search_query = use_signal(String::new);
    let mut active_button = use_signal(|| 0); // Track active button (0 = none, 1 = nav, 2 = routing, 3 = history)
    let mut previous_button = use_signal(|| 0); // Track previous button for animations

    // App mode state
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum AppMode {
        None,
        RouteSelection,
        Movement,
        Paused,
    }
    let mut app_mode = use_signal(|| AppMode::None);

    // Routing modal state
    let mut show_routing = use_signal(|| false);
    let mut routing_from = use_signal(|| None::<RoutingLocation>);
    let mut routing_to = use_signal(|| None::<RoutingLocation>);
    let mut routing_from_query = use_signal(String::new);
    let _routing_to_query = use_signal(String::new); // Reserved for future use
    let mut calculated_routes = use_signal(Vec::<RouteInfo>::new);
    let mut selected_route_index = use_signal(|| None::<usize>);
    let mut modal_collapsed = use_signal(|| false);

    // Route tracking state
    let mut is_tracking = use_signal(|| false);
    let mut show_history = use_signal(|| false);
    let mut saved_routes_count = use_signal(|| 0);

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
                user_speed,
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

    // Set default "from" location to current location
    use_effect(move || {
        if let Some(loc) = user_location() {
            if routing_from().is_none() && show_routing() {
                routing_from.set(Some(RoutingLocation {
                    address: "Current Location".to_string(),
                    lat: loc.lat,
                    lng: loc.lng,
                }));
            }
        }
    });

    // Listen for routes calculated event
    use_effect(move || {
        use wasm_bindgen::prelude::*;
        use wasm_bindgen::JsCast;

        let window = web_sys::window().expect("no global window exists");

        let callback = Closure::wrap(Box::new(move |event: web_sys::Event| {
            let custom_event = event.dyn_ref::<web_sys::CustomEvent>().unwrap();
            let detail = custom_event.detail();

            if let Ok(detail_obj) = detail.dyn_into::<js_sys::Object>() {
                if let Ok(routes_val) = js_sys::Reflect::get(&detail_obj, &"routes".into()) {
                    if let Ok(routes_array) = routes_val.dyn_into::<js_sys::Array>() {
                        let mut routes = Vec::new();
                        for i in 0..routes_array.length() {
                            if let Ok(route_obj) = routes_array.get(i).dyn_into::<js_sys::Object>()
                            {
                                let distance = js_sys::Reflect::get(&route_obj, &"distance".into())
                                    .ok()
                                    .and_then(|v| v.as_f64())
                                    .unwrap_or(0.0);
                                let duration =
                                    js_sys::Reflect::get(&route_obj, &"duration_minutes".into())
                                        .ok()
                                        .and_then(|v| v.as_f64())
                                        .unwrap_or(0.0);

                                routes.push(RouteInfo {
                                    distance,
                                    duration_minutes: duration,
                                    lanes: Vec::new(),
                                });
                            }
                        }
                        calculated_routes.set(routes);
                        // Set app mode to RouteSelection when routes are calculated
                        app_mode.set(AppMode::RouteSelection);
                    }
                }
            }
        }) as Box<dyn FnMut(_)>);

        let _ = window.add_event_listener_with_callback(
            "routesCalculated",
            callback.as_ref().unchecked_ref(),
        );

        callback.forget();
    });

    // Listen for selectRoute event to set selected route index
    use_effect(move || {
        use wasm_bindgen::prelude::*;
        use wasm_bindgen::JsCast;

        let window = web_sys::window().expect("no global window exists");

        let callback = Closure::wrap(Box::new(move |event: web_sys::Event| {
            let custom_event = event.dyn_ref::<web_sys::CustomEvent>().unwrap();
            let detail = custom_event.detail();

            if let Ok(detail_obj) = detail.dyn_into::<js_sys::Object>() {
                if let Ok(index_val) = js_sys::Reflect::get(&detail_obj, &"index".into()) {
                    if let Some(index) = index_val.as_f64() {
                        selected_route_index.set(Some(index as usize));
                    }
                }
            }
        }) as Box<dyn FnMut(_)>);

        let _ = window
            .add_event_listener_with_callback("selectRoute", callback.as_ref().unchecked_ref());

        callback.forget();
    });

    // Listen for map clicks to open routing modal
    use_effect(move || {
        use wasm_bindgen::prelude::*;
        use wasm_bindgen::JsCast;

        let window = web_sys::window().expect("no global window exists");

        let callback = Closure::wrap(Box::new(move |event: web_sys::Event| {
            let custom_event = event.dyn_ref::<web_sys::CustomEvent>().unwrap();
            let detail = custom_event.detail();

            if let Ok(detail_obj) = detail.dyn_into::<js_sys::Object>() {
                let lat = js_sys::Reflect::get(&detail_obj, &"lat".into())
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                let lng = js_sys::Reflect::get(&detail_obj, &"lng".into())
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                let field = js_sys::Reflect::get(&detail_obj, &"field".into())
                    .ok()
                    .and_then(|v| v.as_string())
                    .unwrap_or_else(|| "to".to_string());

                // Open routing modal if not already open
                if !show_routing() {
                    show_routing.set(true);
                    // Only set RouteSelection mode when routes are calculated
                    // app_mode.set(AppMode::RouteSelection);
                    active_button.set(2);
                    show_search.set(false);
                    show_list.set(false);
                    show_history.set(false);
                    modal_collapsed.set(false);

                    // Set from location to current location if available
                    if let Some(loc) = user_location() {
                        routing_from.set(Some(RoutingLocation {
                            address: "Current Location".to_string(),
                            lat: loc.lat,
                            lng: loc.lng,
                        }));
                    }
                }

                // Set location based on field parameter
                let location = RoutingLocation {
                    address: format!("{:.4}, {:.4}", lat, lng),
                    lat,
                    lng,
                };

                if field == "from" {
                    routing_from.set(Some(location));
                } else {
                    routing_to.set(Some(location));
                }
            }
        }) as Box<dyn FnMut(_)>);

        let _ = window.add_event_listener_with_callback(
            "mapClickedForRouting",
            callback.as_ref().unchecked_ref(),
        );

        callback.forget();
    });

    // Update routing mode when modal opens/closes
    use_effect(move || {
        web_set_routing_mode(show_routing());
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
        document::Script { src: ROUTE_TRACKING_JS }
        document::Script { src: ROUTE_HISTORY_UI_JS }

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

                // Speedometer display
                if let Some(speed_ms) = user_speed() {
                    div {
                        id: "speedometer-display",
                        class: "speedometer-display",
                        div {
                            class: "speedometer-icon",
                            img {
                                src: ICON_SPEEDOMETER,
                                alt: "Speed",
                                class: "speedometer-icon-img",
                            }
                        }
                        div {
                            class: "speedometer-value",
                            {
                                // Convert m/s to km/h
                                let speed_kmh = speed_ms * 3.6;
                                format!("{:.1}", speed_kmh)
                            }
                        }
                        div {
                            class: "speedometer-unit",
                            "km/h"
                        }
                    }
                }

                // iPhone-style dock with two sections
                div {
                    id: "dock-container",
                    "data-active": "{active_button()}",
                    "data-previous": "{previous_button()}",
                    "data-mode": match app_mode() {
                        AppMode::None => "none",
                        AppMode::RouteSelection => "route-selection",
                        AppMode::Movement => "movement",
                        AppMode::Paused => "paused",
                    },

                    // Left section: Permanent buttons
                    div {
                        class: "dock-section dock-section-permanent",

                        // Search button
                        button {
                            id: "nav-button",
                            class: "dock-button",
                            "data-active": if active_button() == 1 { "true" } else { "false" },
                            onclick: move |_| {
                                previous_button.set(active_button());
                                show_list.set(false);
                                show_routing.set(false);
                                show_history.set(false);
                                show_search.set(!show_search());
                                if show_search() {
                                    active_button.set(1);
                                } else {
                                    active_button.set(0);
                                }
                            },
                            img {
                                src: ICON_NAV,
                                alt: "Navigate",
                                class: "dock-icon",
                            }
                        }

                        // Route button
                        button {
                            id: "drawer-button",
                            class: "dock-button",
                            "data-active": if active_button() == 2 { "true" } else { "false" },
                            onclick: move |_| {
                                previous_button.set(active_button());
                                show_search.set(false);
                                show_list.set(false);
                                show_history.set(false);
                                show_routing.set(!show_routing());
                                if show_routing() {
                                    active_button.set(2);
                                    modal_collapsed.set(false);
                                    // Only set RouteSelection mode when a route is selected
                                    // app_mode.set(AppMode::RouteSelection);
                                    // Set from location to current location if available
                                    if let Some(loc) = user_location() {
                                        routing_from.set(Some(RoutingLocation {
                                            address: "Current Location".to_string(),
                                            lat: loc.lat,
                                            lng: loc.lng,
                                        }));
                                    }
                                } else {
                                    active_button.set(0);
                                }
                            },
                            img {
                                src: ICON_ROUTE,
                                alt: "Routes",
                                class: "dock-icon",
                            }
                        }

                        // History button
                        button {
                            id: "history-button",
                            class: "dock-button",
                            "data-active": if active_button() == 3 { "true" } else { "false" },
                            onclick: move |_| {
                                previous_button.set(active_button());
                                show_search.set(false);
                                show_list.set(false);
                                show_routing.set(false);
                                show_history.set(!show_history());

                                // Set active button state based on modal visibility
                                if show_history() {
                                    active_button.set(3);
                                    // Update saved routes count when opening history
                                    let count = web_get_saved_routes_count();
                                    saved_routes_count.set(count);
                                    // Populate history list when opening
                                    web_populate_route_history();
                                } else {
                                    active_button.set(0);
                                }
                            },
                            img {
                                src: ICON_HISTORY,
                                alt: "Route History",
                                class: "dock-icon",
                            }
                        }
                    }

                    // Right section: Mode-specific buttons
                    div {
                        class: "dock-section dock-section-mode",

                        // Route selection mode buttons
                        if app_mode() == AppMode::RouteSelection && selected_route_index().is_some() {
                            // Confirm button
                            button {
                                id: "confirm-button",
                                class: "dock-button mode-button",
                                onclick: move |_| {
                                    // Start tracking with selected route
                                    web_start_route_tracking();
                                    is_tracking.set(true);
                                    app_mode.set(AppMode::Movement);
                                    show_routing.set(false);
                                },
                                "✓"
                            }

                            // Reset button
                            button {
                                id: "reset-button",
                                class: "dock-button mode-button",
                                onclick: move |_| {
                                    // Clear route and close modal
                                    selected_route_index.set(None);
                                    calculated_routes.set(Vec::new());
                                    routing_to.set(None);
                                    modal_collapsed.set(false);
                                    show_routing.set(false);
                                    app_mode.set(AppMode::None);
                                    active_button.set(0);
                                    // Clear route from map
                                    web_clear_route();
                                    // Clear destination marker
                                    web_clear_destination_marker();
                                },
                                "↺"
                            }
                        }

                        // Movement mode buttons
                        if app_mode() == AppMode::Movement {
                            // Pause button
                            button {
                                id: "pause-button",
                                class: "dock-button mode-button",
                                onclick: move |_| {
                                    web_pause_route_tracking();
                                    app_mode.set(AppMode::Paused);
                                },
                                "⏸"
                            }

                            // Stop button
                            button {
                                id: "stop-button",
                                class: "dock-button mode-button",
                                onclick: move |_| {
                                    // Stop tracking and show journey info
                                    web_stop_route_tracking();
                                    is_tracking.set(false);
                                    app_mode.set(AppMode::None);
                                    active_button.set(0);
                                    // Clear route from map
                                    web_clear_route();
                                    web_clear_destination_marker();
                                    // Reset routing state
                                    selected_route_index.set(None);
                                    calculated_routes.set(Vec::new());
                                    routing_to.set(None);
                                },
                                img {
                                    src: ICON_STOP,
                                    alt: "Stop",
                                    class: "dock-icon",
                                }
                            }
                        }

                        // Paused mode button
                        if app_mode() == AppMode::Paused {
                            // Resume button
                            button {
                                id: "resume-button",
                                class: "dock-button mode-button",
                                onclick: move |_| {
                                    web_resume_route_tracking();
                                    app_mode.set(AppMode::Movement);
                                },
                                "▶"
                            }

                            // Stop button (also available in paused mode)
                            button {
                                id: "stop-button",
                                class: "dock-button mode-button",
                                onclick: move |_| {
                                    // Stop tracking and show journey info
                                    web_stop_route_tracking();
                                    is_tracking.set(false);
                                    app_mode.set(AppMode::None);
                                    active_button.set(0);
                                    // Clear route from map
                                    web_clear_route();
                                    web_clear_destination_marker();
                                    // Reset routing state
                                    selected_route_index.set(None);
                                    calculated_routes.set(Vec::new());
                                    routing_to.set(None);
                                },
                                img {
                                    src: ICON_STOP,
                                    alt: "Stop",
                                    class: "dock-icon",
                                }
                            }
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

                // Routing Modal
                if show_routing() {
                    div {
                        class: if modal_collapsed() && selected_route_index().is_some() { "routing-modal collapsed" } else { "routing-modal" },
                        onclick: move |evt| {
                            evt.stop_propagation();
                        },

                        // Route inputs section (always visible)
                        div {
                            class: "routing-inputs",
                            style: "padding: 16px; background: color-mix(in srgb, white 20%, transparent); border-radius: 20px 20px 0 0; position: relative;",

                            // From input with buttons
                            div {
                                style: "margin-bottom: 8px;",
                                label {
                                    style: "display: block; font-size: 12px; font-weight: 600; color: rgba(0,0,0,0.7); margin-bottom: 6px;",
                                    "From"
                                }
                                div {
                                    style: "display: flex; gap: 6px; align-items: center;",
                                    input {
                                        id: "from-input",
                                        r#type: "text",
                                        class: "search-input",
                                        style: "flex: 1;",
                                        placeholder: "Current location",
                                        value: if let Some(from) = routing_from() { from.address.clone() } else { routing_from_query() },
                                        oninput: move |evt| {
                                            routing_from_query.set(evt.value().clone());
                                        },
                                    }
                                    button {
                                        class: "location-action-btn",
                                        style: "padding: 10px; background: color-mix(in srgb, #10b981 80%, transparent); border: none; border-radius: 8px; cursor: pointer; display: flex; align-items: center; justify-content: center; min-width: 40px;",
                                        title: "Use current location",
                                        onclick: move |_| {
                                            if let Some(loc) = user_location() {
                                                routing_from.set(Some(RoutingLocation {
                                                    address: "Current Location".to_string(),
                                                    lat: loc.lat,
                                                    lng: loc.lng,
                                                }));
                                                routing_from_query.set(String::new());
                                            }
                                        },
                                        "📍"
                                    }
                                    button {
                                        class: "location-action-btn",
                                        style: "padding: 10px; background: color-mix(in srgb, #3b82f6 80%, transparent); border: none; border-radius: 8px; cursor: pointer; display: flex; align-items: center; justify-content: center; min-width: 40px;",
                                        title: "Click on map",
                                        onclick: move |_| {
                                            // Enable map click mode for "from"
                                            web_set_routing_click_mode("from");
                                        },
                                        "🗺️"
                                    }
                                }
                            }

                            // Flip button
                            div {
                                style: "display: flex; justify-content: center; margin: 6px 0;",
                                button {
                                    class: "flip-locations-btn",
                                    style: "padding: 6px 12px; background: color-mix(in srgb, white 40%, transparent); border: none; border-radius: 8px; cursor: pointer; font-size: 16px;",
                                    title: "Swap locations",
                                    onclick: move |_| {
                                        let temp_from = routing_from();
                                        routing_from.set(routing_to());
                                        routing_to.set(temp_from);
                                        // Clear calculated routes when swapping
                                        calculated_routes.set(Vec::new());
                                        selected_route_index.set(None);
                                    },
                                    "⇅"
                                }
                            }

                            // To input with buttons
                            div {
                                style: "margin-bottom: 12px;",
                                label {
                                    style: "display: block; font-size: 12px; font-weight: 600; color: rgba(0,0,0,0.7); margin-bottom: 6px;",
                                    "To"
                                }
                                div {
                                    style: "display: flex; gap: 6px; align-items: center;",
                                    input {
                                        id: "to-input",
                                        r#type: "text",
                                        class: "search-input",
                                        style: "flex: 1;",
                                        placeholder: "Click on map or search",
                                        value: if let Some(to) = routing_to() { to.address.clone() } else { String::new() },
                                        readonly: true,
                                    }
                                    button {
                                        class: "location-action-btn",
                                        style: "padding: 10px; background: color-mix(in srgb, #10b981 80%, transparent); border: none; border-radius: 8px; cursor: pointer; display: flex; align-items: center; justify-content: center; min-width: 40px;",
                                        title: "Use current location",
                                        onclick: move |_| {
                                            if let Some(loc) = user_location() {
                                                routing_to.set(Some(RoutingLocation {
                                                    address: "Current Location".to_string(),
                                                    lat: loc.lat,
                                                    lng: loc.lng,
                                                }));
                                            }
                                        },
                                        "📍"
                                    }
                                    button {
                                        class: "location-action-btn",
                                        style: "padding: 10px; background: color-mix(in srgb, #3b82f6 80%, transparent); border: none; border-radius: 8px; cursor: pointer; display: flex; align-items: center; justify-content: center; min-width: 40px;",
                                        title: "Click on map",
                                        onclick: move |_| {
                                            // Enable map click mode for "to" (default behavior)
                                            web_set_routing_click_mode("to");
                                        },
                                        "🗺️"
                                    }
                                }
                            }

                            // Calculate button (shown when both locations are set)
                            if routing_from().is_some() && routing_to().is_some() && calculated_routes().is_empty() {
                                button {
                                    class: "calculate-route-btn",
                                    style: "width: 100%; margin-top: 12px; padding: 12px; background: color-mix(in srgb, #3b82f6 80%, transparent); backdrop-filter: blur(10px); border: none; border-radius: 12px; color: white; font-weight: 600; cursor: pointer;",
                                    onclick: move |_| {
                                        // Trigger route calculation
                                        if let (Some(from), Some(to)) = (routing_from(), routing_to()) {
                                            web_calculate_routes(from, to);
                                        }
                                    },
                                    "Find Routes"
                                }
                            }
                        }

                        // Selected route summary (when collapsed)
                        if modal_collapsed() {
                            if let Some(route_idx) = selected_route_index() {
                                if let Some(route) = calculated_routes().get(route_idx) {
                                    div {
                                        class: "selected-route-summary",
                                        style: "padding: 12px 16px; border-top: 1px solid color-mix(in srgb, black 10%, transparent);",
                                        div {
                                            style: "display: flex; justify-content: space-between; align-items: center;",
                                            div {
                                                style: "font-weight: 600; color: rgba(0,0,0,0.9);",
                                                {
                                                    if route.distance >= 1000.0 {
                                                        format!("{:.2} km", route.distance / 1000.0)
                                                    } else {
                                                        format!("{:.0} m", route.distance)
                                                    }
                                                }
                                            }
                                            div {
                                                style: "font-size: 14px; color: rgba(0,0,0,0.6);",
                                                "{route.duration_minutes:.0} min"
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        // Routes list (when expanded)
                        if !modal_collapsed() && !calculated_routes().is_empty() {
                            div {
                                class: "modal-header",
                                style: "border-top: 1px solid color-mix(in srgb, black 10%, transparent);",
                                h3 {
                                    "Available Routes"
                                }
                                p {
                                    "{calculated_routes().len()} route(s) found"
                                }
                            }

                            div {
                                class: "scroll-area",
                                style: "display: flex; flex-direction: column; padding: 12px 16px;",
                                for (index , route) in calculated_routes().iter().enumerate() {
                                    button {
                                        key: "{index}",
                                        class: if Some(index) == selected_route_index() { "route-item selected" } else { "route-item" },
                                        onclick: move |_| {
                                            selected_route_index.set(Some(index));
                                            modal_collapsed.set(true);
                                            // Show route on map
                                            web_display_route(index);
                                        },
                                        div {
                                            style: "display: flex; justify-content: space-between; align-items: center;",
                                            div {
                                                style: "font-weight: 600; font-size: 15px; color: rgba(0,0,0,0.9);",
                                                "Route {index + 1}"
                                            }
                                            div {
                                                style: "text-align: right;",
                                                div {
                                                    style: "font-weight: 600; color: rgba(0,0,0,0.9);",
                                                    {
                                                        if route.distance >= 1000.0 {
                                                            format!("{:.2} km", route.distance / 1000.0)
                                                        } else {
                                                            format!("{:.0} m", route.distance)
                                                        }
                                                    }
                                                }
                                                div {
                                                    style: "font-size: 13px; color: rgba(0,0,0,0.6);",
                                                    "~{route.duration_minutes:.0} min"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        // Expand/Collapse arrow button (shown when route is selected)
                        if selected_route_index().is_some() {
                            button {
                                class: "expand-collapse-btn",
                                style: "width: 100%; padding: 8px; border: none; background: color-mix(in srgb, white 30%, transparent); border-radius: 0 0 20px 20px; cursor: pointer; display: flex; justify-content: center; align-items: center;",
                                onclick: move |_| {
                                    modal_collapsed.set(!modal_collapsed());
                                },
                                div {
                                    class: if modal_collapsed() { "arrow-icon down" } else { "arrow-icon up" },
                                    style: "width: 0; height: 0; border-left: 8px solid transparent; border-right: 8px solid transparent; transition: transform 0.3s;",
                                    style: if modal_collapsed() {
                                        "border-top: 8px solid rgba(0,0,0,0.6); transform: rotate(0deg);"
                                    } else {
                                        "border-bottom: 8px solid rgba(0,0,0,0.6); transform: rotate(180deg);"
                                    }
                                }
                            }
                        }
                    }
                }

                // Route History Modal
                if show_history() {
                    // Modal overlay background
                    div {
                        id: "modal-overlay",
                        onclick: move |_| {
                            show_history.set(false);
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
                                "Route History"
                            }
                            p {
                                "{saved_routes_count()} saved route(s)"
                            }
                        }

                        // Route history list
                        div {
                            id: "route-history-list",
                            class: "scroll-area",
                            style: "display: flex; flex-direction: column; padding: 12px 16px;",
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
    user_speed: Signal<Option<f64>>,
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

    // Setup routing map click handler
    web_setup_routing_map_click();

    // Start geolocation tracking
    if let Err(e) = web_start_geolocation_tracking(user_location, user_speed).await {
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
    mut speed: Signal<Option<f64>>,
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

        // Get speed from Position (speed is in meters per second, can be null)
        let current_speed = coords.speed();
        if let Some(speed_value) = current_speed {
            // Only set speed if it's a valid, non-negative number
            if speed_value.is_finite() && speed_value >= 0.0 {
                speed.set(Some(speed_value));
            } else {
                speed.set(None);
            }
        } else {
            // Speed is not available
            speed.set(None);
        }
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

fn web_calculate_routes(from: RoutingLocation, to: RoutingLocation) {
    use js_sys;
    use wasm_bindgen::JsValue;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"calculateRoutesForModal".into()).and_then(|calc_fn| {
        let args = js_sys::Array::new();

        // Create from location object
        let from_obj = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&from_obj, &"lat".into(), &JsValue::from_f64(from.lat));
        let _ = js_sys::Reflect::set(&from_obj, &"lng".into(), &JsValue::from_f64(from.lng));
        let _ = js_sys::Reflect::set(
            &from_obj,
            &"address".into(),
            &JsValue::from_str(&from.address),
        );

        // Create to location object
        let to_obj = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&to_obj, &"lat".into(), &JsValue::from_f64(to.lat));
        let _ = js_sys::Reflect::set(&to_obj, &"lng".into(), &JsValue::from_f64(to.lng));
        let _ = js_sys::Reflect::set(&to_obj, &"address".into(), &JsValue::from_str(&to.address));

        args.push(&from_obj);
        args.push(&to_obj);
        js_sys::Reflect::apply(&calc_fn.into(), &window, &args)
    });
}

fn web_display_route(route_index: usize) {
    use js_sys;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"displayRouteOnMap".into()).and_then(|display_fn| {
        let args = js_sys::Array::new();
        args.push(&(route_index as f64).into());
        js_sys::Reflect::apply(&display_fn.into(), &window, &args)
    });
}

fn web_clear_route() {
    use js_sys;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"clearRouteFromMap".into()).and_then(|clear_fn| {
        js_sys::Reflect::apply(&clear_fn.into(), &window, &js_sys::Array::new())
    });
}

fn web_clear_destination_marker() {
    use js_sys;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"clearDestinationMarker".into()).and_then(|clear_fn| {
        js_sys::Reflect::apply(&clear_fn.into(), &window, &js_sys::Array::new())
    });
}

fn web_set_routing_mode(enabled: bool) {
    use js_sys;
    use wasm_bindgen::JsValue;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"setRoutingMode".into()).and_then(|mode_fn| {
        let args = js_sys::Array::new();
        args.push(&JsValue::from_bool(enabled));
        js_sys::Reflect::apply(&mode_fn.into(), &window, &args)
    });
}

fn web_set_routing_click_mode(field: &str) {
    use js_sys;
    use wasm_bindgen::JsValue;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"setRoutingClickMode".into()).and_then(|mode_fn| {
        let args = js_sys::Array::new();
        args.push(&JsValue::from_str(field));
        js_sys::Reflect::apply(&mode_fn.into(), &window, &args)
    });
}

fn web_setup_routing_map_click() {
    use js_sys;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"setupRoutingMapClick".into()).and_then(|setup_fn| {
        js_sys::Reflect::apply(&setup_fn.into(), &window, &js_sys::Array::new())
    });
}

// Route tracking JavaScript bridge functions

fn web_start_route_tracking() {
    use js_sys;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"startRouteTracking".into()).and_then(|start_fn| {
        js_sys::Reflect::apply(&start_fn.into(), &window, &js_sys::Array::new())
    });
}

fn web_stop_route_tracking() {
    use js_sys;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"stopRouteTracking".into()).and_then(|stop_fn| {
        js_sys::Reflect::apply(&stop_fn.into(), &window, &js_sys::Array::new())
    });
}

fn web_get_saved_routes_count() -> usize {
    use js_sys;
    use wasm_bindgen::JsCast;

    let window = web_sys::window().expect("no global window exists");
    js_sys::Reflect::get(&window, &"getSavedRoutes".into())
        .and_then(|get_fn| js_sys::Reflect::apply(&get_fn.into(), &window, &js_sys::Array::new()))
        .ok()
        .and_then(|routes| routes.dyn_into::<js_sys::Array>().ok())
        .map(|arr| arr.length() as usize)
        .unwrap_or(0)
}

fn web_pause_route_tracking() {
    use js_sys;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"pauseRouteTracking".into()).and_then(|pause_fn| {
        js_sys::Reflect::apply(&pause_fn.into(), &window, &js_sys::Array::new())
    });
}

fn web_resume_route_tracking() {
    use js_sys;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"resumeRouteTracking".into()).and_then(|resume_fn| {
        js_sys::Reflect::apply(&resume_fn.into(), &window, &js_sys::Array::new())
    });
}

fn web_populate_route_history() {
    use js_sys;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"populateRouteHistory".into()).and_then(|populate_fn| {
        js_sys::Reflect::apply(&populate_fn.into(), &window, &js_sys::Array::new())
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

    // Routing Modal Tests
    #[test]
    fn test_routing_location_creation() {
        let location = RoutingLocation {
            address: "Plaza de la Constitución".to_string(),
            lat: 36.7213,
            lng: -4.4214,
        };

        assert_eq!(location.address, "Plaza de la Constitución");
        assert_eq!(location.lat, 36.7213);
        assert_eq!(location.lng, -4.4214);
    }

    #[test]
    fn test_routing_location_clone() {
        let location1 = RoutingLocation {
            address: "Test Location".to_string(),
            lat: 36.7213,
            lng: -4.4214,
        };

        let location2 = location1.clone();

        assert_eq!(location1.address, location2.address);
        assert_eq!(location1.lat, location2.lat);
        assert_eq!(location1.lng, location2.lng);
    }

    #[test]
    fn test_route_info_creation() {
        let route = RouteInfo {
            distance: 1500.0,
            duration_minutes: 6.0,
            lanes: vec!["Lane 1".to_string(), "Lane 2".to_string()],
        };

        assert_eq!(route.distance, 1500.0);
        assert_eq!(route.duration_minutes, 6.0);
        assert_eq!(route.lanes.len(), 2);
    }

    #[test]
    fn test_route_info_short_distance() {
        // Test route under 1 km
        let route = RouteInfo {
            distance: 850.5,
            duration_minutes: 3.4,
            lanes: vec![],
        };

        assert!(route.distance < 1000.0);
        assert_eq!(route.distance, 850.5);
    }

    #[test]
    fn test_route_info_long_distance() {
        // Test route over 1 km
        let route = RouteInfo {
            distance: 2500.0,
            duration_minutes: 10.0,
            lanes: vec![],
        };

        assert!(route.distance >= 1000.0);
        let distance_km = route.distance / 1000.0;
        assert_eq!(distance_km, 2.5);
    }

    #[test]
    fn test_route_info_duration_calculation() {
        // Test duration calculation (15 km/h average speed)
        let distance_meters = 1000.0; // 1 km
        let expected_duration = (distance_meters / 1000.0) / 15.0 * 60.0; // ~4 minutes

        let route = RouteInfo {
            distance: distance_meters,
            duration_minutes: expected_duration,
            lanes: vec![],
        };

        assert!((route.duration_minutes - 4.0).abs() < 0.1);
    }

    #[test]
    fn test_route_info_clone() {
        let route1 = RouteInfo {
            distance: 1200.0,
            duration_minutes: 4.8,
            lanes: vec!["Lane A".to_string()],
        };

        let route2 = route1.clone();

        assert_eq!(route1.distance, route2.distance);
        assert_eq!(route1.duration_minutes, route2.duration_minutes);
    }

    #[test]
    fn test_route_info_serialization() {
        let route = RouteInfo {
            distance: 1500.0,
            duration_minutes: 6.0,
            lanes: vec!["Lane 1".to_string()],
        };

        // Test that we can serialize (lanes field is skipped)
        let json = serde_json::to_string(&route).unwrap();
        assert!(json.contains("distance"));
        assert!(json.contains("duration_minutes"));
        assert!(!json.contains("lanes")); // Should be skipped
    }

    #[test]
    fn test_route_info_deserialization() {
        let json = r#"{"distance":1500.0,"duration_minutes":6.0}"#;
        let route: RouteInfo = serde_json::from_str(json).unwrap();

        assert_eq!(route.distance, 1500.0);
        assert_eq!(route.duration_minutes, 6.0);
        assert_eq!(route.lanes.len(), 0); // Should be empty since it's skipped
    }

    #[test]
    fn test_routing_location_with_coordinates() {
        let malaga_center = RoutingLocation {
            address: "Málaga Center".to_string(),
            lat: 36.7213,
            lng: -4.4214,
        };

        let malaga_airport = RoutingLocation {
            address: "Málaga Airport".to_string(),
            lat: 36.6749,
            lng: -4.4990,
        };

        // Verify coordinates are in Málaga area
        assert!(malaga_center.lat > 36.0 && malaga_center.lat < 37.0);
        assert!(malaga_center.lng > -5.0 && malaga_center.lng < -4.0);

        assert!(malaga_airport.lat > 36.0 && malaga_airport.lat < 37.0);
        assert!(malaga_airport.lng > -5.0 && malaga_airport.lng < -4.0);
    }

    #[test]
    fn test_route_comparison_by_distance() {
        let route1 = RouteInfo {
            distance: 1000.0,
            duration_minutes: 4.0,
            lanes: vec![],
        };

        let route2 = RouteInfo {
            distance: 1500.0,
            duration_minutes: 6.0,
            lanes: vec![],
        };

        // Route 1 should be shorter
        assert!(route1.distance < route2.distance);
    }

    #[test]
    fn test_multiple_routes_ordering() {
        let mut routes = [
            RouteInfo {
                distance: 2000.0,
                duration_minutes: 8.0,
                lanes: vec![],
            },
            RouteInfo {
                distance: 1000.0,
                duration_minutes: 4.0,
                lanes: vec![],
            },
            RouteInfo {
                distance: 1500.0,
                duration_minutes: 6.0,
                lanes: vec![],
            },
        ];

        // Sort by distance (shortest first)
        routes.sort_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap());

        assert_eq!(routes[0].distance, 1000.0);
        assert_eq!(routes[1].distance, 1500.0);
        assert_eq!(routes[2].distance, 2000.0);
    }

    // Speedometer Tests
    #[test]
    fn test_speed_conversion_ms_to_kmh() {
        // Test conversion from m/s to km/h
        let speed_ms = 10.0; // 10 m/s
        let speed_kmh = speed_ms * 3.6;
        assert_eq!(speed_kmh, 36.0); // Should be 36 km/h
    }

    #[test]
    fn test_speed_conversion_zero() {
        let speed_ms = 0.0;
        let speed_kmh = speed_ms * 3.6;
        assert_eq!(speed_kmh, 0.0);
    }

    #[test]
    fn test_speed_conversion_typical_bike_speed() {
        // Typical bike speed: 15 km/h = 4.17 m/s
        let speed_ms: f64 = 4.17;
        let speed_kmh = speed_ms * 3.6;
        assert!((speed_kmh - 15.0).abs() < 0.1); // Allow small floating point difference
    }

    #[test]
    fn test_speed_conversion_fast_bike_speed() {
        // Fast bike speed: 30 km/h = 8.33 m/s
        let speed_ms: f64 = 8.33;
        let speed_kmh = speed_ms * 3.6;
        assert!((speed_kmh - 30.0).abs() < 0.1);
    }

    #[test]
    fn test_speed_is_finite() {
        // Test that we check for finite speeds
        let speed_ms: f64 = 5.0;
        assert!(speed_ms.is_finite());
        assert!(speed_ms >= 0.0);
    }

    #[test]
    fn test_speed_not_negative() {
        // Speed should not be negative
        let speed_ms = -5.0;
        assert!(speed_ms < 0.0); // Negative speeds are invalid
    }

    #[test]
    fn test_speed_formatting() {
        // Test speed formatting to 1 decimal place
        let speed_ms = 5.555;
        let speed_kmh = speed_ms * 3.6;
        let formatted = format!("{:.1}", speed_kmh);
        assert_eq!(formatted, "20.0");
    }

    #[test]
    fn test_speed_formatting_precision() {
        // Test speed formatting with different values
        let speed_ms = 10.27;
        let speed_kmh = speed_ms * 3.6;
        let formatted = format!("{:.1}", speed_kmh);
        assert_eq!(formatted, "37.0");
    }
}
