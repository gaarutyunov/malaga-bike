use crate::webgl_map_component::WebGLMap;
use dioxus::prelude::*;

// Static assets for routing
#[allow(dead_code)]
const TURF_BUNDLE_JS: Asset = asset!("/assets/turf-bundle.js");
#[allow(dead_code)]
const DRAW_BIKE_LANES_JS: Asset = asset!("/assets/draw-bike-lanes.js");
#[allow(dead_code)]
const ROUTE_TRACKING_JS: Asset = asset!("/assets/route-tracking.js");
#[allow(dead_code)]
const WEBGL_ROUTING_BRIDGE_JS: Asset = asset!("/assets/webgl-routing-bridge.js");

// Demo app for WebGL renderer
#[allow(dead_code)]
#[component]
pub fn WebGLDemo() -> Element {
    rsx! {
        document::Meta {
            name: "viewport",
            content: "width=device-width, initial-scale=1.0"
        }

        // Load JavaScript dependencies
        document::Script { src: TURF_BUNDLE_JS }
        document::Script { src: DRAW_BIKE_LANES_JS }
        document::Script { src: ROUTE_TRACKING_JS }
        document::Script { src: WEBGL_ROUTING_BRIDGE_JS }

        style {
            r#"
                * {{
                    margin: 0;
                    padding: 0;
                    box-sizing: border-box;
                }}

                body {{
                    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
                    overflow: hidden;
                }}

                #app-container {{
                    width: 100vw;
                    height: 100vh;
                    position: fixed;
                    top: 0;
                    left: 0;
                }}
            "#
        }

        div {
            id: "app-container",

            WebGLMap {
                geojson_url: "/assets/carriles-bici.geojson".to_string()
            }
        }
    }
}
