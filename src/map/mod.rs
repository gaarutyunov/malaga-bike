// Map interface module - Platform-agnostic map abstractions
//
// This module defines traits that any map implementation must provide.
// This allows us to swap map libraries (e.g., MapLibre GL JS → maplibre-rs) without changing core logic.

pub mod types;

#[cfg(target_arch = "wasm32")]
pub mod maplibre;

use crate::geometry::LatLng;
use types::{LayerStyle, MapBounds, Marker, Popup};

/// Trait for map implementations
///
/// This defines the contract that any map provider must fulfill.
/// Implementations can be MapLibre GL JS, maplibre-rs, or any other map library.
pub trait MapProvider {
    /// Initialize the map
    fn initialize(&mut self, container_id: &str, center: LatLng, zoom: f64) -> Result<(), String>;

    /// Set the map center
    fn set_center(&mut self, center: LatLng);

    /// Set the zoom level
    fn set_zoom(&mut self, zoom: f64);

    /// Fly to a location with animation
    fn fly_to(&mut self, center: LatLng, zoom: f64, duration_ms: u32);

    /// Fit the map to show all given bounds
    fn fit_bounds(&mut self, bounds: MapBounds, padding: u32);

    /// Add a GeoJSON source
    fn add_geojson_source(&mut self, source_id: &str, geojson: &str) -> Result<(), String>;

    /// Add a layer
    fn add_layer(
        &mut self,
        layer_id: &str,
        source_id: &str,
        style: LayerStyle,
    ) -> Result<(), String>;

    /// Remove a layer
    fn remove_layer(&mut self, layer_id: &str) -> Result<(), String>;

    /// Remove a source
    fn remove_source(&mut self, source_id: &str) -> Result<(), String>;

    /// Add a marker
    fn add_marker(&mut self, marker: Marker) -> Result<String, String>; // Returns marker ID

    /// Remove a marker
    fn remove_marker(&mut self, marker_id: &str) -> Result<(), String>;

    /// Show a popup
    fn show_popup(&mut self, popup: Popup) -> Result<(), String>;

    /// Hide all popups
    fn hide_popups(&mut self);
}

/// Trait for map event handling
pub trait MapEvents {
    /// Called when the map is clicked
    fn on_click(&mut self, callback: Box<dyn Fn(LatLng)>);

    /// Called when a layer feature is clicked
    fn on_layer_click(&mut self, layer_id: &str, callback: Box<dyn Fn(serde_json::Value)>);

    /// Called when the map is moved
    fn on_move(&mut self, callback: Box<dyn Fn()>);
}
