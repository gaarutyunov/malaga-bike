use nalgebra::Matrix4;
use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, WebGlBuffer, WebGlProgram, WebGlRenderingContext, WebGlShader};

// Vertex shader for rendering lines (minimal design)
const VERTEX_SHADER: &str = r#"
    attribute vec2 a_position;
    uniform mat4 u_projection;
    uniform mat4 u_view;

    void main() {
        gl_Position = u_projection * u_view * vec4(a_position, 0.0, 1.0);
    }
"#;

// Fragment shader for lines
const FRAGMENT_SHADER: &str = r#"
    precision mediump float;
    uniform vec4 u_color;

    void main() {
        gl_FragColor = u_color;
    }
"#;

// Grid vertex shader
const GRID_VERTEX_SHADER: &str = r#"
    attribute vec2 a_position;
    uniform mat4 u_projection;
    uniform mat4 u_view;

    void main() {
        gl_Position = u_projection * u_view * vec4(a_position, 0.0, 1.0);
    }
"#;

// Grid fragment shader
const GRID_FRAGMENT_SHADER: &str = r#"
    precision mediump float;
    uniform vec4 u_color;

    void main() {
        gl_FragColor = u_color;
    }
"#;

pub struct WebGLRenderer {
    #[allow(dead_code)]
    canvas: HtmlCanvasElement,
    gl: WebGlRenderingContext,
    line_program: WebGlProgram,
    grid_program: WebGlProgram,

    // Camera/view state
    pub center_lat: f32,
    pub center_lon: f32,
    pub zoom: f32,
    pub width: f32,
    pub height: f32,

    // Buffers
    #[allow(dead_code)]
    line_buffer: Option<WebGlBuffer>,
    #[allow(dead_code)]
    grid_buffer: Option<WebGlBuffer>,

    // Interaction state
    pub is_dragging: bool,
    pub drag_start_x: f32,
    pub drag_start_y: f32,
    pub drag_start_lat: f32,
    pub drag_start_lon: f32,

    // User location
    user_location: Option<(f32, f32)>, // (lat, lon)
}

impl WebGLRenderer {
    pub fn new(canvas: HtmlCanvasElement) -> Result<Self, String> {
        let gl = canvas
            .get_context("webgl")
            .map_err(|_| "Failed to get WebGL context")?
            .ok_or("WebGL context is None")?
            .dyn_into::<WebGlRenderingContext>()
            .map_err(|_| "Failed to cast to WebGlRenderingContext")?;

        // Create shader programs
        let line_program = create_program(&gl, VERTEX_SHADER, FRAGMENT_SHADER)?;
        let grid_program = create_program(&gl, GRID_VERTEX_SHADER, GRID_FRAGMENT_SHADER)?;

        let width = canvas.width() as f32;
        let height = canvas.height() as f32;

        // Set viewport
        gl.viewport(0, 0, canvas.width() as i32, canvas.height() as i32);

        // Enable blending for transparency
        gl.enable(WebGlRenderingContext::BLEND);
        gl.blend_func(
            WebGlRenderingContext::SRC_ALPHA,
            WebGlRenderingContext::ONE_MINUS_SRC_ALPHA,
        );

        Ok(Self {
            canvas,
            gl,
            line_program,
            grid_program,
            center_lat: 36.7213, // Malaga center
            center_lon: -4.4214,
            zoom: 14.0,
            width,
            height,
            line_buffer: None,
            grid_buffer: None,
            is_dragging: false,
            drag_start_x: 0.0,
            drag_start_y: 0.0,
            drag_start_lat: 0.0,
            drag_start_lon: 0.0,
            user_location: None,
        })
    }

    // Set user location
    pub fn set_user_location(&mut self, lat: f32, lon: f32) {
        self.user_location = Some((lat, lon));
    }

    // Draw user location marker
    pub fn draw_user_location(&self) {
        if let Some((lat, lon)) = self.user_location {
            let (x, y) = self.lat_lon_to_ndc(lat, lon);

            // Create circle vertices for user marker
            let segments = 16;
            let radius_ndc = 0.015; // Radius in NDC space
            let mut vertices = Vec::new();

            // Create triangle fan for filled circle
            for i in 0..=segments {
                let angle = (i as f32 / segments as f32) * 2.0 * std::f32::consts::PI;
                let px = x + angle.cos() * radius_ndc;
                let py = y + angle.sin() * radius_ndc;
                vertices.push(px);
                vertices.push(py);
            }

            // Create buffer
            let buffer = self
                .gl
                .create_buffer()
                .ok_or("Failed to create buffer")
                .unwrap();
            self.gl
                .bind_buffer(WebGlRenderingContext::ARRAY_BUFFER, Some(&buffer));

            unsafe {
                let array = js_sys::Float32Array::view(&vertices);
                self.gl.buffer_data_with_array_buffer_view(
                    WebGlRenderingContext::ARRAY_BUFFER,
                    &array,
                    WebGlRenderingContext::STATIC_DRAW,
                );
            }

            self.gl.use_program(Some(&self.line_program));

            // Set up attributes
            let position_loc =
                self.gl
                    .get_attrib_location(&self.line_program, "a_position") as u32;
            self.gl.enable_vertex_attrib_array(position_loc);
            self.gl.vertex_attrib_pointer_with_i32(
                position_loc,
                2,
                WebGlRenderingContext::FLOAT,
                false,
                0,
                0,
            );

            // Set color - red for user location
            let color_loc = self.gl.get_uniform_location(&self.line_program, "u_color");
            self.gl.uniform4f(color_loc.as_ref(), 0.94, 0.27, 0.27, 0.9); // Red color

            // Set projection and view matrices
            self.set_matrices(&self.line_program);

            // Draw filled circle
            self.gl.draw_arrays(
                WebGlRenderingContext::TRIANGLE_FAN,
                0,
                (vertices.len() / 2) as i32,
            );

            self.gl.disable_vertex_attrib_array(position_loc);
        }
    }

    // Convert lat/lon to normalized device coordinates
    fn lat_lon_to_ndc(&self, lat: f32, lon: f32) -> (f32, f32) {
        // Web Mercator projection
        let scale = 2.0_f32.powf(self.zoom);

        // Convert to world coordinates (0-1 range)
        let world_x = (lon + 180.0) / 360.0;
        let lat_rad = lat.to_radians();
        let merc_n = (lat_rad / 2.0 + std::f32::consts::PI / 4.0).tan().ln();
        let world_y = (1.0 - merc_n / std::f32::consts::PI) / 2.0;

        // Center on the view
        let center_x = (self.center_lon + 180.0) / 360.0;
        let center_lat_rad = self.center_lat.to_radians();
        let center_merc_n = (center_lat_rad / 2.0 + std::f32::consts::PI / 4.0)
            .tan()
            .ln();
        let center_y = (1.0 - center_merc_n / std::f32::consts::PI) / 2.0;

        // Scale to viewport
        let aspect = self.width / self.height;
        let x = (world_x - center_x) * scale * aspect * 2.0;
        let y = (world_y - center_y) * scale * 2.0;

        (x, -y) // Flip Y for screen coordinates
    }

    // Convert screen coordinates to lat/lon
    pub fn screen_to_lat_lon(&self, screen_x: f32, screen_y: f32) -> (f32, f32) {
        let scale = 2.0_f32.powf(self.zoom);
        let aspect = self.width / self.height;

        // Convert from screen to NDC
        let ndc_x = (screen_x / self.width) * 2.0 - 1.0;
        let ndc_y = -((screen_y / self.height) * 2.0 - 1.0);

        // Convert from NDC to world coordinates
        let center_x = (self.center_lon + 180.0) / 360.0;
        let center_lat_rad = self.center_lat.to_radians();
        let center_merc_n = (center_lat_rad / 2.0 + std::f32::consts::PI / 4.0)
            .tan()
            .ln();
        let center_y = (1.0 - center_merc_n / std::f32::consts::PI) / 2.0;

        let world_x = center_x + (ndc_x / (scale * aspect * 2.0));
        let world_y = center_y - (ndc_y / (scale * 2.0));

        // Convert to lat/lon
        let lon = world_x * 360.0 - 180.0;
        let merc_n = (1.0 - world_y * 2.0) * std::f32::consts::PI;
        let lat = 2.0 * (merc_n.exp().atan() - std::f32::consts::PI / 4.0).to_degrees();

        (lat, lon)
    }

    // Clear the canvas with background color
    pub fn clear(&self) {
        self.gl.clear_color(0.97, 0.98, 0.98, 1.0); // Minimal light gray background
        self.gl.clear(WebGlRenderingContext::COLOR_BUFFER_BIT);
    }

    // Draw a minimal grid
    pub fn draw_grid(&self) {
        let grid_lines = self.generate_grid_lines();

        if grid_lines.is_empty() {
            return;
        }

        // Create or update buffer
        let buffer = self
            .gl
            .create_buffer()
            .ok_or("Failed to create buffer")
            .unwrap();
        self.gl
            .bind_buffer(WebGlRenderingContext::ARRAY_BUFFER, Some(&buffer));

        unsafe {
            let array = js_sys::Float32Array::view(&grid_lines);
            self.gl.buffer_data_with_array_buffer_view(
                WebGlRenderingContext::ARRAY_BUFFER,
                &array,
                WebGlRenderingContext::STATIC_DRAW,
            );
        }

        self.gl.use_program(Some(&self.grid_program));

        // Set up attributes
        let position_loc =
            self.gl
                .get_attrib_location(&self.grid_program, "a_position") as u32;
        self.gl.enable_vertex_attrib_array(position_loc);
        self.gl.vertex_attrib_pointer_with_i32(
            position_loc,
            2,
            WebGlRenderingContext::FLOAT,
            false,
            0,
            0,
        );

        // Set color (light gray)
        let color_loc = self.gl.get_uniform_location(&self.grid_program, "u_color");
        self.gl.uniform4f(color_loc.as_ref(), 0.91, 0.93, 0.94, 0.3);

        // Set projection and view matrices
        self.set_matrices(&self.grid_program);

        // Draw lines
        self.gl.line_width(1.0);
        self.gl.draw_arrays(
            WebGlRenderingContext::LINES,
            0,
            (grid_lines.len() / 2) as i32,
        );

        self.gl.disable_vertex_attrib_array(position_loc);
    }

    // Generate grid line vertices
    fn generate_grid_lines(&self) -> Vec<f32> {
        let mut lines = Vec::new();

        // Calculate grid spacing based on zoom level
        let grid_spacing = 0.01 / 2.0_f32.powf(self.zoom - 14.0);

        // Calculate bounds
        let (top_lat, left_lon) = self.screen_to_lat_lon(0.0, 0.0);
        let (bottom_lat, right_lon) = self.screen_to_lat_lon(self.width, self.height);

        // Vertical lines
        let mut lon = (left_lon / grid_spacing).floor() * grid_spacing;
        while lon <= right_lon {
            let (x1, y1) = self.lat_lon_to_ndc(top_lat, lon);
            let (x2, y2) = self.lat_lon_to_ndc(bottom_lat, lon);
            lines.extend_from_slice(&[x1, y1, x2, y2]);
            lon += grid_spacing;
        }

        // Horizontal lines
        let mut lat = (bottom_lat / grid_spacing).floor() * grid_spacing;
        while lat <= top_lat {
            let (x1, y1) = self.lat_lon_to_ndc(lat, left_lon);
            let (x2, y2) = self.lat_lon_to_ndc(lat, right_lon);
            lines.extend_from_slice(&[x1, y1, x2, y2]);
            lat += grid_spacing;
        }

        lines
    }

    // Draw line strings from GeoJSON coordinates
    pub fn draw_line_string(&self, coordinates: &[(f32, f32)], color: [f32; 4]) {
        if coordinates.len() < 2 {
            return;
        }

        // Convert coordinates to NDC
        let mut vertices = Vec::new();
        for &(lon, lat) in coordinates {
            let (x, y) = self.lat_lon_to_ndc(lat, lon);
            vertices.push(x);
            vertices.push(y);
        }

        // Create buffer
        let buffer = self
            .gl
            .create_buffer()
            .ok_or("Failed to create buffer")
            .unwrap();
        self.gl
            .bind_buffer(WebGlRenderingContext::ARRAY_BUFFER, Some(&buffer));

        unsafe {
            let array = js_sys::Float32Array::view(&vertices);
            self.gl.buffer_data_with_array_buffer_view(
                WebGlRenderingContext::ARRAY_BUFFER,
                &array,
                WebGlRenderingContext::STATIC_DRAW,
            );
        }

        self.gl.use_program(Some(&self.line_program));

        // Set up attributes
        let position_loc =
            self.gl
                .get_attrib_location(&self.line_program, "a_position") as u32;
        self.gl.enable_vertex_attrib_array(position_loc);
        self.gl.vertex_attrib_pointer_with_i32(
            position_loc,
            2,
            WebGlRenderingContext::FLOAT,
            false,
            0,
            0,
        );

        // Set color
        let color_loc = self.gl.get_uniform_location(&self.line_program, "u_color");
        self.gl
            .uniform4f(color_loc.as_ref(), color[0], color[1], color[2], color[3]);

        // Set projection and view matrices
        self.set_matrices(&self.line_program);

        // Draw line strip
        self.gl.line_width(2.0);
        self.gl.draw_arrays(
            WebGlRenderingContext::LINE_STRIP,
            0,
            coordinates.len() as i32,
        );

        self.gl.disable_vertex_attrib_array(position_loc);
    }

    // Set projection and view matrices
    fn set_matrices(&self, program: &WebGlProgram) {
        // Create orthographic projection matrix
        let projection = Matrix4::new_orthographic(-1.0, 1.0, -1.0, 1.0, -1.0, 1.0);
        let view = Matrix4::identity();

        let proj_loc = self.gl.get_uniform_location(program, "u_projection");
        let view_loc = self.gl.get_uniform_location(program, "u_view");

        let proj_slice = projection.as_slice();
        let view_slice = view.as_slice();

        self.gl
            .uniform_matrix4fv_with_f32_array(proj_loc.as_ref(), false, proj_slice);
        self.gl
            .uniform_matrix4fv_with_f32_array(view_loc.as_ref(), false, view_slice);
    }

    // Zoom in/out
    pub fn set_zoom(&mut self, delta: f32) {
        self.zoom = (self.zoom + delta).clamp(10.0, 18.0);
    }

    // Pan the view
    pub fn pan(&mut self, dx: f32, dy: f32) {
        let scale = 2.0_f32.powf(self.zoom);
        let aspect = self.width / self.height;

        // Convert pixel delta to world coordinates
        let world_dx = (dx / self.width) * 2.0 / (scale * aspect * 2.0) * 360.0;
        let world_dy = (dy / self.height) * 2.0 / (scale * 2.0);

        // Update center
        self.center_lon -= world_dx;

        // For latitude, we need to account for Mercator projection
        let center_lat_rad = self.center_lat.to_radians();
        let center_merc_n = (center_lat_rad / 2.0 + std::f32::consts::PI / 4.0)
            .tan()
            .ln();
        let new_merc_n = center_merc_n + world_dy * std::f32::consts::PI;
        self.center_lat = 2.0 * (new_merc_n.exp().atan() - std::f32::consts::PI / 4.0).to_degrees();

        // Clamp latitude
        self.center_lat = self.center_lat.clamp(-85.0, 85.0);
        self.center_lon = ((self.center_lon + 180.0) % 360.0) - 180.0;
    }

    // Resize canvas
    #[allow(dead_code)]
    pub fn resize(&mut self, width: u32, height: u32) {
        self.canvas.set_width(width);
        self.canvas.set_height(height);
        self.width = width as f32;
        self.height = height as f32;
        self.gl.viewport(0, 0, width as i32, height as i32);
    }
}

// Helper function to compile shader
fn compile_shader(
    gl: &WebGlRenderingContext,
    shader_type: u32,
    source: &str,
) -> Result<WebGlShader, String> {
    let shader = gl
        .create_shader(shader_type)
        .ok_or("Failed to create shader")?;

    gl.shader_source(&shader, source);
    gl.compile_shader(&shader);

    if gl
        .get_shader_parameter(&shader, WebGlRenderingContext::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(shader)
    } else {
        Err(gl
            .get_shader_info_log(&shader)
            .unwrap_or_else(|| "Unknown error compiling shader".to_string()))
    }
}

// Helper function to create shader program
fn create_program(
    gl: &WebGlRenderingContext,
    vertex_source: &str,
    fragment_source: &str,
) -> Result<WebGlProgram, String> {
    let vertex_shader = compile_shader(gl, WebGlRenderingContext::VERTEX_SHADER, vertex_source)?;
    let fragment_shader =
        compile_shader(gl, WebGlRenderingContext::FRAGMENT_SHADER, fragment_source)?;

    let program = gl.create_program().ok_or("Failed to create program")?;

    gl.attach_shader(&program, &vertex_shader);
    gl.attach_shader(&program, &fragment_shader);
    gl.link_program(&program);

    if gl
        .get_program_parameter(&program, WebGlRenderingContext::LINK_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(program)
    } else {
        Err(gl
            .get_program_info_log(&program)
            .unwrap_or_else(|| "Unknown error linking program".to_string()))
    }
}
