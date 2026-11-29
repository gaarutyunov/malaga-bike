// Malaga Bike Lanes - Core Library
//
// This library contains all the core logic and algorithms for the bike lanes application.
// It's designed to be platform-agnostic, with map rendering being the only platform-specific concern.

pub mod geometry;
pub mod graph;
pub mod map;
pub mod routing;
pub mod search;
pub mod tracking;

#[cfg(target_arch = "wasm32")]
pub mod wasm;

// Re-export commonly used types
pub use geometry::{Distance, LatLng};
pub use graph::LaneGraph;
pub use routing::{Route, RouteInfo};
