use dioxus::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlCanvasElement;

use crate::map_data::{load_geojson, GeoJSON};
use crate::webgl_renderer::WebGLRenderer;

// Thread-local storage for API instance
thread_local! {
    static GLOBAL_API: RefCell<Option<WebGLMapAPI>> = const { RefCell::new(None) };
}

// Global function for Playwright tests to update user marker
// Note: Function name is camelCase to match JavaScript naming convention
#[wasm_bindgen]
#[allow(non_snake_case)]
pub fn updateUserMarker(_map_id: String, lat: f32, lng: f32) {
    GLOBAL_API.with(|api| {
        if let Some(api_instance) = api.borrow_mut().as_mut() {
            api_instance.set_user_location(lat, lng);
        }
    });
}

// Create JavaScript-accessible API
#[wasm_bindgen]
#[derive(Clone)]
#[allow(clippy::type_complexity)]
pub struct WebGLMapAPI {
    renderer: Rc<RefCell<WebGLRenderer>>,
    has_data: Rc<RefCell<bool>>,
    user_location: Rc<RefCell<Option<(f32, f32)>>>,
    location_follow_enabled: Rc<RefCell<bool>>,
    // Routing state
    route_layers: Rc<RefCell<std::collections::HashMap<String, bool>>>,
    current_route: Rc<RefCell<Option<Vec<(f32, f32)>>>>,
    destination_marker: Rc<RefCell<Option<(f32, f32)>>>,
}

#[wasm_bindgen]
impl WebGLMapAPI {
    #[wasm_bindgen(js_name = getCenter)]
    pub fn get_center(&self) -> JsValue {
        let r = self.renderer.borrow();
        let obj = js_sys::Object::new();
        js_sys::Reflect::set(&obj, &"lat".into(), &r.center_lat.into()).unwrap();
        js_sys::Reflect::set(&obj, &"lng".into(), &r.center_lon.into()).unwrap();
        obj.into()
    }

    #[wasm_bindgen(js_name = getZoom)]
    pub fn get_zoom(&self) -> f32 {
        self.renderer.borrow().zoom
    }

    #[wasm_bindgen(js_name = setCenter)]
    pub fn set_center(&mut self, lat: f32, lng: f32) {
        let mut r = self.renderer.borrow_mut();
        r.center_lat = lat;
        r.center_lon = lng;
    }

    #[wasm_bindgen(js_name = flyTo)]
    pub fn fly_to(&mut self, options: JsValue) {
        // Parse options object {center: [lng, lat], zoom: number, duration: number}
        if let Ok(obj) = options.dyn_into::<js_sys::Object>() {
            let mut r = self.renderer.borrow_mut();

            // Get center array [lng, lat]
            if let Ok(center) = js_sys::Reflect::get(&obj, &"center".into()) {
                if let Ok(center_array) = center.dyn_into::<js_sys::Array>() {
                    if center_array.length() >= 2 {
                        let lng =
                            center_array.get(0).as_f64().unwrap_or(r.center_lon as f64) as f32;
                        let lat =
                            center_array.get(1).as_f64().unwrap_or(r.center_lat as f64) as f32;
                        r.center_lon = lng;
                        r.center_lat = lat;
                    }
                }
            }

            // Get zoom
            if let Ok(zoom) = js_sys::Reflect::get(&obj, &"zoom".into()) {
                if let Some(z) = zoom.as_f64() {
                    r.zoom = (z as f32).clamp(10.0, 18.0);
                }
            }
        }
    }

    #[wasm_bindgen(js_name = hasSource)]
    pub fn has_source(&self, _name: &str) -> bool {
        // Return true if data is loaded
        *self.has_data.borrow()
    }

    #[wasm_bindgen(js_name = hasLayer)]
    pub fn has_layer(&self, _name: &str) -> bool {
        // Return true if data is loaded
        *self.has_data.borrow()
    }

    #[wasm_bindgen(js_name = getLayer)]
    pub fn get_layer(&self, name: &str) -> JsValue {
        // Check if layer exists in route_layers
        if self.route_layers.borrow().contains_key(name) {
            // Return a truthy value (non-undefined) to indicate layer exists
            let obj = js_sys::Object::new();
            js_sys::Reflect::set(&obj, &"id".into(), &JsValue::from_str(name)).unwrap();
            obj.into()
        } else {
            JsValue::UNDEFINED
        }
    }

    #[wasm_bindgen(js_name = addRouteLayer)]
    pub fn add_route_layer(&self, name: &str, route_coords: JsValue) {
        // Parse route coordinates from JavaScript array
        if let Ok(coords_array) = route_coords.dyn_into::<js_sys::Array>() {
            let mut route = Vec::new();
            for i in 0..coords_array.length() {
                if let Ok(point) = coords_array.get(i).dyn_into::<js_sys::Array>() {
                    if point.length() >= 2 {
                        let lng = point.get(0).as_f64().unwrap_or(0.0) as f32;
                        let lat = point.get(1).as_f64().unwrap_or(0.0) as f32;
                        route.push((lat, lng));
                    }
                }
            }
            if !route.is_empty() {
                *self.current_route.borrow_mut() = Some(route);
                self.route_layers
                    .borrow_mut()
                    .insert(name.to_string(), true);
            }
        }
    }

    #[wasm_bindgen(js_name = removeLayer)]
    pub fn remove_layer(&self, name: &str) {
        self.route_layers.borrow_mut().remove(name);
        if name.starts_with("bike-route") || name == "destination-marker" {
            *self.current_route.borrow_mut() = None;
            *self.destination_marker.borrow_mut() = None;
        }
    }

    #[wasm_bindgen(js_name = setDestinationMarker)]
    pub fn set_destination_marker(&self, lat: f32, lng: f32) {
        *self.destination_marker.borrow_mut() = Some((lat, lng));
        self.route_layers
            .borrow_mut()
            .insert("destination-marker".to_string(), true);
    }

    #[wasm_bindgen(js_name = setUserLocation)]
    pub fn set_user_location(&mut self, lat: f32, lng: f32) {
        *self.user_location.borrow_mut() = Some((lat, lng));

        // Update global variable
        let window = web_sys::window().unwrap();
        let user_loc = js_sys::Object::new();
        js_sys::Reflect::set(&user_loc, &"lat".into(), &lat.into()).unwrap();
        js_sys::Reflect::set(&user_loc, &"lng".into(), &lng.into()).unwrap();
        js_sys::Reflect::set(&window, &"malagaBikeUserLocation".into(), &user_loc.into()).unwrap();

        if *self.location_follow_enabled.borrow() {
            let mut r = self.renderer.borrow_mut();
            r.center_lat = lat;
            r.center_lon = lng;
        }
    }

    #[wasm_bindgen(js_name = enableLocationFollow)]
    pub fn enable_location_follow(&mut self, enabled: bool) {
        *self.location_follow_enabled.borrow_mut() = enabled;

        // Update global variable
        let window = web_sys::window().unwrap();
        js_sys::Reflect::set(
            &window,
            &"malagaBikeLocationFollowEnabled".into(),
            &JsValue::from(enabled),
        )
        .unwrap();

        if enabled {
            if let Some((lat, lng)) = *self.user_location.borrow() {
                let mut r = self.renderer.borrow_mut();
                r.center_lat = lat;
                r.center_lon = lng;
            }
        }
    }

    #[wasm_bindgen(js_name = isLocationFollowEnabled)]
    pub fn is_location_follow_enabled(&self) -> bool {
        *self.location_follow_enabled.borrow()
    }

    #[wasm_bindgen(js_name = getUserLocation)]
    pub fn get_user_location(&self) -> JsValue {
        match *self.user_location.borrow() {
            Some((lat, lng)) => {
                let obj = js_sys::Object::new();
                js_sys::Reflect::set(&obj, &"lat".into(), &lat.into()).unwrap();
                js_sys::Reflect::set(&obj, &"lng".into(), &lng.into()).unwrap();
                obj.into()
            }
            None => JsValue::NULL,
        }
    }
}

#[component]
pub fn WebGLMap(geojson_url: String) -> Element {
    let mut renderer = use_signal(|| None::<Rc<RefCell<WebGLRenderer>>>);
    let mut geojson_data = use_signal(|| None::<GeoJSON>);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);
    let user_location = use_signal(|| None::<(f32, f32)>);
    let mut location_follow = use_signal(|| false);

    // Initialize WebGL renderer
    use_effect(move || {
        let url = geojson_url.clone();
        spawn(async move {
            // Delay to ensure DOM is ready and WASM is fully initialized
            gloo_timers::future::TimeoutFuture::new(300).await;

            // Get canvas element with better error handling
            let window = match web_sys::window() {
                Some(w) => w,
                None => {
                    error.set(Some("No global window available".to_string()));
                    loading.set(false);
                    return;
                }
            };

            let document = match window.document() {
                Some(d) => d,
                None => {
                    error.set(Some("No document available".to_string()));
                    loading.set(false);
                    return;
                }
            };

            let canvas = match document.get_element_by_id("webgl-canvas") {
                Some(el) => match el.dyn_into::<HtmlCanvasElement>() {
                    Ok(c) => c,
                    Err(_) => {
                        error.set(Some("Element 'webgl-canvas' is not a canvas".to_string()));
                        loading.set(false);
                        return;
                    }
                },
                None => {
                    error.set(Some("Canvas element 'webgl-canvas' not found".to_string()));
                    loading.set(false);
                    return;
                }
            };

            // Set canvas size to window size
            canvas.set_width(window.inner_width().unwrap().as_f64().unwrap() as u32);
            canvas.set_height(window.inner_height().unwrap().as_f64().unwrap() as u32);

            // Create renderer
            match WebGLRenderer::new(canvas.clone()) {
                Ok(gl_renderer) => {
                    let renderer_rc = Rc::new(RefCell::new(gl_renderer));
                    renderer.set(Some(renderer_rc.clone()));

                    // Create and expose WebGL Map API
                    let has_data = Rc::new(RefCell::new(false));
                    let api = WebGLMapAPI {
                        renderer: renderer_rc.clone(),
                        has_data: has_data.clone(),
                        user_location: Rc::new(RefCell::new(None)),
                        location_follow_enabled: Rc::new(RefCell::new(false)),
                        route_layers: Rc::new(RefCell::new(std::collections::HashMap::new())),
                        current_route: Rc::new(RefCell::new(None)),
                        destination_marker: Rc::new(RefCell::new(None)),
                    };

                    // Store in thread_local for updateUserMarker function
                    GLOBAL_API.with(|global| {
                        *global.borrow_mut() = Some(api.clone());
                    });

                    // Expose to window.malagaBikeMap
                    let window = web_sys::window().unwrap();
                    js_sys::Reflect::set(&window, &"malagaBikeMap".into(), &JsValue::from(api))
                        .unwrap();

                    // Initialize global variables for tests
                    // Set default user location (Málaga city center)
                    let default_user_loc = js_sys::Object::new();
                    js_sys::Reflect::set(&default_user_loc, &"lat".into(), &36.7213_f32.into())
                        .unwrap();
                    js_sys::Reflect::set(&default_user_loc, &"lng".into(), &(-4.4214_f32).into())
                        .unwrap();
                    js_sys::Reflect::set(
                        &window,
                        &"malagaBikeUserLocation".into(),
                        &default_user_loc.into(),
                    )
                    .unwrap();

                    // Set location follow disabled by default
                    js_sys::Reflect::set(
                        &window,
                        &"malagaBikeLocationFollowEnabled".into(),
                        &JsValue::from(false),
                    )
                    .unwrap();

                    // Expose updateUserMarker function on window for tests
                    // Create a JavaScript closure that calls our Rust function
                    let closure = wasm_bindgen::closure::Closure::wrap(Box::new(
                        |map_id: String, lat: f32, lng: f32| {
                            updateUserMarker(map_id, lat, lng);
                        },
                    )
                        as Box<dyn Fn(String, f32, f32)>);
                    js_sys::Reflect::set(
                        &window,
                        &"updateUserMarker".into(),
                        closure.as_ref().unchecked_ref(),
                    )
                    .unwrap();
                    closure.forget(); // Prevent the closure from being dropped

                    // Load GeoJSON data
                    match load_geojson(&url).await {
                        Ok(data) => {
                            // Calculate center from data bounds
                            if let Some((lon, lat)) = data.center() {
                                renderer_rc.borrow_mut().center_lat = lat;
                                renderer_rc.borrow_mut().center_lon = lon;
                            }

                            // Expose data to JavaScript for routing
                            let window = web_sys::window().unwrap();
                            if let Ok(data_js) = serde_wasm_bindgen::to_value(&data) {
                                js_sys::Reflect::set(
                                    &window,
                                    &"malagaBikeLanesData".into(),
                                    &data_js,
                                )
                                .unwrap();
                                web_sys::console::log_1(
                                    &"Bike lanes data exposed to window.malagaBikeLanesData".into(),
                                );
                            }

                            geojson_data.set(Some(data));
                            loading.set(false);

                            // Initial render
                            render_map(
                                renderer_rc.clone(),
                                &geojson_data.read(),
                                &user_location.read(),
                            );

                            // Update API has_data flag (no need to recreate API)
                            *has_data.borrow_mut() = true;

                            // Dispatch event to signal data is ready for routing
                            let event = web_sys::CustomEvent::new("bikeLanesDataReady").unwrap();
                            window.dispatch_event(&event).unwrap();
                        }
                        Err(e) => {
                            error.set(Some(format!("Failed to load GeoJSON: {}", e)));
                            loading.set(false);
                        }
                    }
                }
                Err(e) => {
                    error.set(Some(format!("Failed to initialize WebGL: {}", e)));
                    loading.set(false);
                }
            }
        });
    });

    // Handle mouse events
    let on_mousedown = move |evt: Event<MouseData>| {
        if let Some(renderer_rc) = renderer.read().as_ref() {
            let mut r = renderer_rc.borrow_mut();
            r.is_dragging = true;
            r.drag_start_x = evt.page_coordinates().x as f32;
            r.drag_start_y = evt.page_coordinates().y as f32;
            r.drag_start_lat = r.center_lat;
            r.drag_start_lon = r.center_lon;
        }
    };

    let on_mousemove = move |evt: Event<MouseData>| {
        if let Some(renderer_rc) = renderer.read().as_ref() {
            let mut r = renderer_rc.borrow_mut();
            if r.is_dragging {
                let dx = evt.page_coordinates().x as f32 - r.drag_start_x;
                let dy = evt.page_coordinates().y as f32 - r.drag_start_y;

                r.center_lat = r.drag_start_lat;
                r.center_lon = r.drag_start_lon;
                r.pan(dx, dy);

                drop(r);
                render_map(
                    renderer_rc.clone(),
                    &geojson_data.read(),
                    &user_location.read(),
                );
            }
        }
    };

    let on_mouseup = move |_evt: Event<MouseData>| {
        if let Some(renderer_rc) = renderer.read().as_ref() {
            renderer_rc.borrow_mut().is_dragging = false;
        }
    };

    let on_click = move |evt: Event<MouseData>| {
        // Dispatch mapClickedForRouting event with lat/lng
        if let Some(renderer_rc) = renderer.read().as_ref() {
            let r = renderer_rc.borrow();

            // Convert screen coordinates to lat/lng
            let (lat, lng) = r.screen_to_lat_lon(
                evt.page_coordinates().x as f32,
                evt.page_coordinates().y as f32,
            );

            drop(r);

            // Dispatch custom event
            let window = web_sys::window().unwrap();
            let event_init = web_sys::CustomEventInit::new();
            let detail = js_sys::Object::new();
            js_sys::Reflect::set(&detail, &"lat".into(), &(lat as f64).into()).unwrap();
            js_sys::Reflect::set(&detail, &"lng".into(), &(lng as f64).into()).unwrap();
            event_init.set_detail(&detail.into());

            let event =
                web_sys::CustomEvent::new_with_event_init_dict("mapClickedForRouting", &event_init)
                    .unwrap();

            window.dispatch_event(&event).unwrap();
        }
    };

    let on_wheel = move |evt: Event<WheelData>| {
        evt.stop_propagation();

        if let Some(renderer_rc) = renderer.read().as_ref() {
            let delta = if evt.delta().strip_units().y > 0.0 {
                -0.5
            } else {
                0.5
            };
            renderer_rc.borrow_mut().set_zoom(delta);
            render_map(
                renderer_rc.clone(),
                &geojson_data.read(),
                &user_location.read(),
            );
        }
    };

    // Location button handler
    let on_location_click = move |_| {
        location_follow.set(!location_follow());

        // Update global window variable and API
        let window = web_sys::window().unwrap();
        let enabled = location_follow();
        js_sys::Reflect::set(
            &window,
            &"malagaBikeLocationFollowEnabled".into(),
            &JsValue::from(enabled),
        )
        .unwrap();

        // If enabling and we have user location, center on it
        if enabled {
            if let Some((lat, lng)) = *user_location.read() {
                if let Some(renderer_rc) = renderer.read().as_ref() {
                    renderer_rc.borrow_mut().center_lat = lat;
                    renderer_rc.borrow_mut().center_lon = lng;
                    render_map(
                        renderer_rc.clone(),
                        &geojson_data.read(),
                        &user_location.read(),
                    );
                }
            }
        }
    };

    rsx! {
        div {
            id: "webgl-map-container",
            style: "width: 100%; height: 100%; position: relative; background: #f8f9fa;",

            if loading() {
                div {
                    style: "position: absolute; top: 50%; left: 50%; transform: translate(-50%, -50%); text-align: center; font-family: monospace;",
                    "Loading map..."
                }
            }

            if let Some(err) = error() {
                div {
                    style: "position: absolute; top: 50%; left: 50%; transform: translate(-50%, -50%); text-align: center; font-family: monospace; color: red;",
                    "Error: {err}"
                }
            }

            canvas {
                id: "webgl-canvas",
                style: "display: block; width: 100%; height: 100%;",
                onmousedown: on_mousedown,
                onmousemove: on_mousemove,
                onmouseup: on_mouseup,
                onclick: on_click,
                onwheel: on_wheel,
            }

            // Minimal UI overlay
            div {
                style: "position: absolute; top: 10px; left: 10px; font-family: monospace; font-size: 11px; color: #495057; background: rgba(255,255,255,0.8); padding: 8px; border-radius: 4px;",

                if let Some(renderer_rc) = renderer.read().as_ref() {
                    {
                        let r = renderer_rc.borrow();
                        let feature_count = geojson_data.read().as_ref().map(|g| g.features.len()).unwrap_or(0);
                        rsx! {
                            div { "Zoom: {r.zoom:.1}" }
                            div { "Center: {r.center_lat:.4}, {r.center_lon:.4}" }
                            div { "Features: {feature_count}" }
                        }
                    }
                }
            }

            // Zoom controls
            div {
                style: "position: absolute; top: 10px; right: 10px; display: flex; flex-direction: column; gap: 5px;",

                button {
                    style: "width: 32px; height: 32px; background: white; border: 1px solid #ccc; border-radius: 4px; cursor: pointer; font-size: 18px; font-weight: bold;",
                    onclick: move |_| {
                        if let Some(renderer_rc) = renderer.read().as_ref() {
                            renderer_rc.borrow_mut().set_zoom(0.5);
                            render_map(renderer_rc.clone(), &geojson_data.read(), &user_location.read());
                        }
                    },
                    "+"
                }

                button {
                    style: "width: 32px; height: 32px; background: white; border: 1px solid #ccc; border-radius: 4px; cursor: pointer; font-size: 18px; font-weight: bold;",
                    onclick: move |_| {
                        if let Some(renderer_rc) = renderer.read().as_ref() {
                            renderer_rc.borrow_mut().set_zoom(-0.5);
                            render_map(renderer_rc.clone(), &geojson_data.read(), &user_location.read());
                        }
                    },
                    "−"
                }

                // Location button
                button {
                    class: "location-button",
                    style: "width: 32px; height: 32px; background: white; border: 1px solid #ccc; border-radius: 4px; cursor: pointer; font-size: 16px; margin-top: 5px;",
                    onclick: on_location_click,
                    "📍"
                }
            }

            // Controls info
            div {
                style: "position: absolute; bottom: 10px; left: 10px; font-family: monospace; font-size: 10px; color: #6c757d; background: rgba(255,255,255,0.8); padding: 6px; border-radius: 4px;",
                "Drag to pan • Scroll to zoom"
            }
        }
    }
}

// Helper function to render the map
fn render_map(
    renderer_rc: Rc<RefCell<WebGLRenderer>>,
    geojson_data: &Option<GeoJSON>,
    user_location: &Option<(f32, f32)>,
) {
    // Set user location first (needs mutable borrow)
    if let Some((lat, lon)) = user_location {
        renderer_rc.borrow_mut().set_user_location(*lat, *lon);
    }

    // Now render with immutable borrow
    let renderer = renderer_rc.borrow();

    // Clear canvas
    renderer.clear();

    // Draw grid
    renderer.draw_grid();

    // Draw features
    if let Some(data) = geojson_data {
        for feature in &data.features {
            let line_coords = feature.geometry.to_line_coords();

            for line in line_coords {
                // Green color for bike lanes (minimal design)
                let color = [0.06, 0.73, 0.51, 0.8]; // #10b981 with alpha
                renderer.draw_line_string(&line, color);
            }
        }
    }

    // Draw user location marker
    if user_location.is_some() {
        renderer.draw_user_location();
    }
}
