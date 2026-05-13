// SUMMARY: Global WorldState singleton leveraging thread-safe concurrent dashmaps for tracking.

use dashmap::DashMap;
use std::sync::Arc;
use crate::cortex::tracking::ExtendedKalmanFilter;

pub struct WorldState {
    // Thread-safe map mapping track IDs to their active EKF
    pub active_tracks: DashMap<u64, ExtendedKalmanFilter>,
}

impl WorldState {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            active_tracks: DashMap::new(),
        })
    }
}