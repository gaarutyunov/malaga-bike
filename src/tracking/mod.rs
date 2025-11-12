// Route tracking module - GPS tracking and route recording
//
// This module provides route tracking logic that's platform-agnostic

pub mod recorder;
pub mod types;

pub use recorder::RouteRecorder;
pub use types::{TrackedRoute, TrackingPoint};
