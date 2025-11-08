mod map_data;
mod webgl_demo;
mod webgl_map_component;
mod webgl_renderer;

use webgl_demo::WebGLDemo;

fn main() {
    dioxus::launch(WebGLDemo);
}
