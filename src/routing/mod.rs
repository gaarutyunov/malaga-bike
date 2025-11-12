// Routing module - Route calculations and pathfinding
//
// This module uses the graph to find routes and provides high-level routing functions.

mod calculator;
mod types;

pub use calculator::{calculate_route, find_nearest_lane, find_nearest_point_on_lane};
pub use types::{NearestLaneResult, Route, RouteInfo};
