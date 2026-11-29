// WASM bindings for exposing Rust functions to JavaScript
//
// This module provides WASM bindings for all core functionality.

use crate::geometry::{format_distance, haversine_distance, LatLng};
use crate::routing::RouteInfo;
use wasm_bindgen::prelude::*;

/// Calculate distance between two points (exposed to JavaScript)
#[wasm_bindgen]
pub fn calculate_distance_wasm(lat1: f64, lng1: f64, lat2: f64, lng2: f64) -> f64 {
    let point1 = LatLng::new(lat1, lng1);
    let point2 = LatLng::new(lat2, lng2);
    haversine_distance(&point1, &point2)
}

/// Format distance for display (exposed to JavaScript)
#[wasm_bindgen]
pub fn format_distance_wasm(meters: f64) -> String {
    format_distance(meters)
}

/// Calculate route info from distance (exposed to JavaScript)
#[wasm_bindgen]
pub fn calculate_route_info_wasm(distance: f64) -> JsValue {
    let info = RouteInfo::new(distance);
    serde_wasm_bindgen::to_value(&info).unwrap_or(JsValue::NULL)
}

// Note: More complex functions (graph building, routing) will be added as needed
// For now, these basic functions demonstrate the WASM binding pattern
