mod map_data;
mod webgl_demo;
mod webgl_map_component;
mod webgl_renderer;

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsValue;

// Static assets
#[allow(dead_code)]
const BIKE_LANES_URL: Asset = asset!("/assets/carriles-bici.geojson");

// JavaScript dependencies for routing
const TURF_BUNDLE_JS: Asset = asset!("/assets/turf-bundle.js");
const DRAW_BIKE_LANES_JS: Asset = asset!("/assets/draw-bike-lanes.js");
const ROUTE_TRACKING_JS: Asset = asset!("/assets/route-tracking.js");
const WEBGL_ROUTING_BRIDGE_JS: Asset = asset!("/assets/webgl-routing-bridge.js");

// Icon assets
const ICON_NAV: Asset = asset!("/assets/nav.svg");
const ICON_ROUTE: Asset = asset!("/assets/route.svg");
const ICON_STOP: Asset = asset!("/assets/stop.svg");
const ICON_HISTORY: Asset = asset!("/assets/history.svg");
const ICON_SPEEDOMETER: Asset = asset!("/assets/speedometer.svg");

#[derive(Debug, Clone, Copy)]
struct LatLng {
    lat: f64,
    lng: f64,
}

impl LatLng {
    #[allow(dead_code)]
    fn new(lat: f64, lng: f64) -> Self {
        Self { lat, lng }
    }

    #[allow(dead_code)]
    fn distance_to(&self, other: &LatLng) -> f64 {
        const EARTH_RADIUS_M: f64 = 6371000.0;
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

#[allow(dead_code)]
#[derive(Debug, Clone)]
struct BikeLane {
    name: String,
    street_name: String,
    length_meters: f64,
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

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
struct GeoJsonFeatureCollection {
    #[serde(rename = "type")]
    type_: String,
    features: Vec<GeoJsonFeature>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
struct GeoJsonFeature {
    #[serde(rename = "type")]
    type_: String,
    properties: serde_json::Value,
    geometry: GeoJsonGeometry,
}

#[allow(dead_code)]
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
    let user_location = use_signal(|| None::<LatLng>);
    let user_speed = use_signal(|| None::<f64>);
    let mut active_button = use_signal(|| 0);
    let mut previous_button = use_signal(|| 0);

    // App mode state
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum AppMode {
        None,
        RouteSelection,
        Movement,
        Paused,
    }
    let mut app_mode = use_signal(|| AppMode::None);

    // Routing state
    let mut show_routing = use_signal(|| false);
    let mut routing_from = use_signal(|| None::<RoutingLocation>);
    let mut routing_to = use_signal(|| None::<RoutingLocation>);
    let mut routing_from_query = use_signal(String::new);
    let mut calculated_routes = use_signal(Vec::<RouteInfo>::new);
    let mut selected_route_index = use_signal(|| None::<usize>);
    let mut modal_collapsed = use_signal(|| false);

    // Route tracking state
    let mut is_tracking = use_signal(|| false);
    let mut show_history = use_signal(|| false);
    let mut saved_routes_count = use_signal(|| 0);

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

    // Listen for selectRoute event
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

                if !show_routing() {
                    show_routing.set(true);
                    app_mode.set(AppMode::RouteSelection);
                    active_button.set(2);
                    modal_collapsed.set(false);

                    if let Some(loc) = user_location() {
                        routing_from.set(Some(RoutingLocation {
                            address: "Current Location".to_string(),
                            lat: loc.lat,
                            lng: loc.lng,
                        }));
                    }
                }

                routing_to.set(Some(RoutingLocation {
                    address: format!("{:.4}, {:.4}", lat, lng),
                    lat,
                    lng,
                }));
            }
        }) as Box<dyn FnMut(_)>);

        let _ = window.add_event_listener_with_callback(
            "mapClickedForRouting",
            callback.as_ref().unchecked_ref(),
        );

        callback.forget();
    });

    // Sync show_routing with window.routingModalOpen
    use_effect(move || {
        let window = web_sys::window().expect("no global window exists");
        let is_open = show_routing();
        js_sys::Reflect::set(&window, &"routingModalOpen".into(), &JsValue::from(is_open)).unwrap();
    });

    rsx! {
        document::Meta {
            name: "viewport",
            content: "width=device-width, initial-scale=1.0, viewport-fit=cover"
        }

        // Load JavaScript dependencies for routing
        document::Script { src: TURF_BUNDLE_JS }
        document::Script { src: DRAW_BIKE_LANES_JS }
        document::Script { src: ROUTE_TRACKING_JS }
        document::Script { src: WEBGL_ROUTING_BRIDGE_JS }

        style {
            {include_str!("../assets/styles.css")}
        }

        div {
            id: "app-container",
            style: "width: 100vw; height: 100vh; position: fixed; top: 0; left: 0;",

            // WebGL Map Component
            webgl_map_component::WebGLMap {
                geojson_url: "/assets/carriles-bici.geojson".to_string()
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

            // iPhone-style dock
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

                // Permanent buttons section
                div {
                    class: "dock-section dock-section-permanent",

                    button {
                        id: "nav-button",
                        class: "dock-button",
                        "data-active": if active_button() == 1 { "true" } else { "false" },
                        onclick: move |_| {
                            previous_button.set(active_button());
                            active_button.set(1);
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
                            show_routing.set(!show_routing());

                            // Sync with window.routingModalOpen immediately
                            let window = web_sys::window().expect("no global window exists");
                            let is_open = show_routing();
                            js_sys::Reflect::set(
                                &window,
                                &"routingModalOpen".into(),
                                &JsValue::from(is_open),
                            )
                            .unwrap();

                            if show_routing() {
                                modal_collapsed.set(false);
                                app_mode.set(AppMode::RouteSelection);
                                if let Some(loc) = user_location() {
                                    routing_from.set(Some(RoutingLocation {
                                        address: "Current Location".to_string(),
                                        lat: loc.lat,
                                        lng: loc.lng,
                                    }));
                                }
                            }
                        },
                        img {
                            src: ICON_ROUTE,
                            alt: "Routes",
                            class: "dock-icon",
                        }
                    }

                    button {
                        id: "history-button",
                        class: "dock-button",
                        "data-active": if active_button() == 3 { "true" } else { "false" },
                        onclick: move |_| {
                            previous_button.set(active_button());
                            active_button.set(3);
                            show_routing.set(false);
                            show_history.set(!show_history());

                            if show_history() {
                                let count = web_get_saved_routes_count();
                                saved_routes_count.set(count);
                            }
                        },
                        img {
                            src: ICON_HISTORY,
                            alt: "Route History",
                            class: "dock-icon",
                        }
                    }
                }

                // Mode-specific buttons section
                div {
                    class: "dock-section dock-section-mode",

                    if app_mode() == AppMode::RouteSelection && selected_route_index().is_some() {
                        button {
                            id: "confirm-button",
                            class: "dock-button mode-button",
                            onclick: move |_| {
                                web_start_route_tracking();
                                is_tracking.set(true);
                                app_mode.set(AppMode::Movement);
                                show_routing.set(false);
                            },
                            "✓"
                        }

                        button {
                            id: "reset-button",
                            class: "dock-button mode-button",
                            onclick: move |_| {
                                selected_route_index.set(None);
                                calculated_routes.set(Vec::new());
                                routing_to.set(None);
                                modal_collapsed.set(false);
                                show_routing.set(false);
                                app_mode.set(AppMode::None);
                                active_button.set(0);
                                web_clear_route();
                            },
                            "↺"
                        }
                    }

                    if app_mode() == AppMode::Movement {
                        button {
                            id: "pause-button",
                            class: "dock-button mode-button",
                            onclick: move |_| {
                                web_pause_route_tracking();
                                app_mode.set(AppMode::Paused);
                            },
                            "⏸"
                        }

                        button {
                            id: "stop-button",
                            class: "dock-button mode-button",
                            onclick: move |_| {
                                web_stop_route_tracking();
                                is_tracking.set(false);
                                app_mode.set(AppMode::None);
                                active_button.set(0);
                            },
                            img {
                                src: ICON_STOP,
                                alt: "Stop",
                                class: "dock-icon",
                            }
                        }
                    }

                    if app_mode() == AppMode::Paused {
                        button {
                            id: "resume-button",
                            class: "dock-button mode-button",
                            onclick: move |_| {
                                web_resume_route_tracking();
                                app_mode.set(AppMode::Movement);
                            },
                            "▶"
                        }

                        button {
                            id: "stop-button",
                            class: "dock-button mode-button",
                            onclick: move |_| {
                                web_stop_route_tracking();
                                is_tracking.set(false);
                                app_mode.set(AppMode::None);
                                active_button.set(0);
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

            // Routing Modal
            if show_routing() {
                div {
                    class: if modal_collapsed() && selected_route_index().is_some() { "routing-modal collapsed" } else { "routing-modal" },
                    onclick: move |evt| {
                        evt.stop_propagation();
                    },

                    div {
                        class: "routing-inputs",
                        style: "padding: 16px; background: color-mix(in srgb, white 20%, transparent); border-radius: 20px 20px 0 0;",

                        div {
                            style: "margin-bottom: 12px;",
                            label {
                                style: "display: block; font-size: 12px; font-weight: 600; color: rgba(0,0,0,0.7); margin-bottom: 6px;",
                                "From"
                            }
                            input {
                                r#type: "text",
                                class: "search-input",
                                placeholder: "Current location",
                                value: "{routing_from_query()}",
                                oninput: move |evt| {
                                    routing_from_query.set(evt.value().clone());
                                },
                            }
                        }

                        div {
                            style: "margin-bottom: 0;",
                            label {
                                style: "display: block; font-size: 12px; font-weight: 600; color: rgba(0,0,0,0.7); margin-bottom: 6px;",
                                "To"
                            }
                            if let Some(to_loc) = routing_to() {
                                div {
                                    style: "padding: 12px; background: color-mix(in srgb, white 50%, transparent); border-radius: 10px; font-size: 14px;",
                                    "{to_loc.address}"
                                }
                            } else {
                                div {
                                    style: "padding: 12px; background: color-mix(in srgb, white 30%, transparent); border-radius: 10px; font-size: 14px; color: rgba(0,0,0,0.5); text-align: center; font-style: italic;",
                                    "Click on map to set destination"
                                }
                            }
                        }

                        if routing_from().is_some() && routing_to().is_some() && calculated_routes().is_empty() {
                            button {
                                class: "calculate-route-btn",
                                style: "width: 100%; margin-top: 12px; padding: 12px; background: color-mix(in srgb, #3b82f6 80%, transparent); border: none; border-radius: 12px; color: white; font-weight: 600; cursor: pointer;",
                                onclick: move |_| {
                                    if let (Some(from), Some(to)) = (routing_from(), routing_to()) {
                                        web_calculate_routes(from, to);
                                    }
                                },
                                "Find Routes"
                            }
                        }
                    }

                    if modal_collapsed() {
                        if let Some(route_idx) = selected_route_index() {
                            if let Some(route) = calculated_routes().get(route_idx) {
                                div {
                                    class: "selected-route-summary",
                                    style: "padding: 12px 16px; border-top: 1px solid color-mix(in srgb, black 10%, transparent);",
                                    div {
                                        style: "display: flex; justify-content: space-between;",
                                        div {
                                            style: "font-weight: 600;",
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

                    if !modal_collapsed() && !calculated_routes().is_empty() {
                        div {
                            class: "modal-header",
                            style: "border-top: 1px solid color-mix(in srgb, black 10%, transparent);",
                            h3 { "Available Routes" }
                            p { "{calculated_routes().len()} route(s) found" }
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
                                        web_display_route(index);
                                    },
                                    div {
                                        style: "display: flex; justify-content: space-between;",
                                        div {
                                            style: "font-weight: 600;",
                                            "Route {index + 1}"
                                        }
                                        div {
                                            style: "text-align: right;",
                                            div {
                                                style: "font-weight: 600;",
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

                    if selected_route_index().is_some() {
                        button {
                            class: "expand-collapse-btn",
                            style: "width: 100%; padding: 8px; border: none; background: color-mix(in srgb, white 30%, transparent); border-radius: 0 0 20px 20px; cursor: pointer;",
                            onclick: move |_| {
                                modal_collapsed.set(!modal_collapsed());
                            },
                            div {
                                class: if modal_collapsed() { "arrow-icon down" } else { "arrow-icon up" },
                                style: if modal_collapsed() {
                                    "width: 0; height: 0; border-left: 8px solid transparent; border-right: 8px solid transparent; border-top: 8px solid rgba(0,0,0,0.6);"
                                } else {
                                    "width: 0; height: 0; border-left: 8px solid transparent; border-right: 8px solid transparent; border-bottom: 8px solid rgba(0,0,0,0.6);"
                                }
                            }
                        }
                    }
                }
            }

            // Route History Modal
            if show_history() {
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

                    div {
                        class: "modal-header",
                        h3 { "Route History" }
                        p { "{saved_routes_count()} saved route(s)" }
                    }

                    div {
                        id: "route-history-list",
                        class: "scroll-area",
                        style: "display: flex; flex-direction: column; padding: 12px 16px;",
                    }
                }
            }
        }
    }
}

// JavaScript bridge functions for WebGL routing
fn web_calculate_routes(from: RoutingLocation, to: RoutingLocation) {
    use js_sys;
    use wasm_bindgen::JsValue;

    let window = web_sys::window().expect("no global window exists");
    let _ = js_sys::Reflect::get(&window, &"calculateRoutesForModal".into()).and_then(|calc_fn| {
        let args = js_sys::Array::new();
        let from_obj = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&from_obj, &"lat".into(), &JsValue::from_f64(from.lat));
        let _ = js_sys::Reflect::set(&from_obj, &"lng".into(), &JsValue::from_f64(from.lng));
        let _ = js_sys::Reflect::set(
            &from_obj,
            &"address".into(),
            &JsValue::from_str(&from.address),
        );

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
        assert!(
            distance < 0.01,
            "Distance should be near zero, got {}",
            distance
        );
    }

    #[test]
    fn test_latlng_distance_calculation() {
        let plaza = LatLng::new(36.7213, -4.4214);
        let cathedral = LatLng::new(36.7201, -4.4183);
        let distance = plaza.distance_to(&cathedral);
        assert!(
            distance > 250.0 && distance < 350.0,
            "Distance should be around 280-300m, got {}",
            distance
        );
    }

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
    fn test_route_info_creation() {
        let route = RouteInfo {
            distance: 1500.0,
            duration_minutes: 6.0,
            lanes: vec!["Lane 1".to_string()],
        };
        assert_eq!(route.distance, 1500.0);
        assert_eq!(route.duration_minutes, 6.0);
    }
}
