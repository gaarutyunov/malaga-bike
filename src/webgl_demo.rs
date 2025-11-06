use crate::webgl_map_component::WebGLMap;
use dioxus::prelude::*;

// Demo app for WebGL renderer
#[component]
pub fn WebGLDemo() -> Element {
    rsx! {
        document::Meta {
            name: "viewport",
            content: "width=device-width, initial-scale=1.0"
        }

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
