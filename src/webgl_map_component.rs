use dioxus::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, MouseEvent, WheelEvent};

use crate::map_data::{load_geojson, GeoJSON};
use crate::webgl_renderer::WebGLRenderer;

#[component]
pub fn WebGLMap(geojson_url: String) -> Element {
    let renderer = use_signal(|| None::<Rc<RefCell<WebGLRenderer>>>);
    let geojson_data = use_signal(|| None::<GeoJSON>);
    let loading = use_signal(|| true);
    let error = use_signal(|| None::<String>);

    // Initialize WebGL renderer
    use_effect(move || {
        spawn(async move {
            // Get canvas element
            let window = web_sys::window().expect("no global window");
            let document = window.document().expect("no document");
            let canvas = document
                .get_element_by_id("webgl-canvas")
                .expect("no canvas element")
                .dyn_into::<HtmlCanvasElement>()
                .expect("not a canvas");

            // Set canvas size to window size
            canvas.set_width(window.inner_width().unwrap().as_f64().unwrap() as u32);
            canvas.set_height(window.inner_height().unwrap().as_f64().unwrap() as u32);

            // Create renderer
            match WebGLRenderer::new(canvas.clone()) {
                Ok(gl_renderer) => {
                    let renderer_rc = Rc::new(RefCell::new(gl_renderer));
                    renderer.set(Some(renderer_rc.clone()));

                    // Load GeoJSON data
                    match load_geojson(&geojson_url).await {
                        Ok(data) => {
                            // Calculate center from data bounds
                            if let Some((lon, lat)) = data.center() {
                                renderer_rc.borrow_mut().center_lat = lat;
                                renderer_rc.borrow_mut().center_lon = lon;
                            }

                            geojson_data.set(Some(data));
                            loading.set(false);

                            // Initial render
                            render_map(renderer_rc.clone(), &geojson_data.read());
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
                render_map(renderer_rc.clone(), &geojson_data.read());
            }
        }
    };

    let on_mouseup = move |_evt: Event<MouseData>| {
        if let Some(renderer_rc) = renderer.read().as_ref() {
            renderer_rc.borrow_mut().is_dragging = false;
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
            render_map(renderer_rc.clone(), &geojson_data.read());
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
                onwheel: on_wheel,
            }

            // Minimal UI overlay
            div {
                style: "position: absolute; top: 10px; left: 10px; font-family: monospace; font-size: 11px; color: #495057; background: rgba(255,255,255,0.8); padding: 8px; border-radius: 4px;",

                if let Some(renderer_rc) = renderer.read().as_ref() {
                    {
                        let r = renderer_rc.borrow();
                        rsx! {
                            div { "Zoom: {r.zoom:.1}" }
                            div { "Center: {r.center_lat:.4}, {r.center_lon:.4}" }
                            div {
                                "Features: "
                                {geojson_data.read().as_ref().map(|g| g.features.len()).unwrap_or(0)}
                            }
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
                            render_map(renderer_rc.clone(), &geojson_data.read());
                        }
                    },
                    "+"
                }

                button {
                    style: "width: 32px; height: 32px; background: white; border: 1px solid #ccc; border-radius: 4px; cursor: pointer; font-size: 18px; font-weight: bold;",
                    onclick: move |_| {
                        if let Some(renderer_rc) = renderer.read().as_ref() {
                            renderer_rc.borrow_mut().set_zoom(-0.5);
                            render_map(renderer_rc.clone(), &geojson_data.read());
                        }
                    },
                    "−"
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
fn render_map(renderer_rc: Rc<RefCell<WebGLRenderer>>, geojson_data: &Option<GeoJSON>) {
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
}
