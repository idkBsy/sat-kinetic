// SUMMARY: Riemannian Manifold mapping and Fisher Information Metric computation for robust track attribution.

use crate::cortex::detector::DetectionEvent;

#[derive(Debug, Clone)]
pub struct TrackManifold {
    pub tracks: Vec<KineticTrack>,
}

#[derive(Debug, Clone)]
pub struct KineticTrack {
    pub id: u64,
    pub state_theta: [f32; 2], 
    pub fisher_info_matrix: [[f32; 2]; 2], // 2x2 Metric Tensor g_ij
}

impl TrackManifold {
    pub fn new() -> Self {
        Self { tracks: Vec::new() }
    }

    /// Computes the geodesic distance on the statistical manifold using the Fisher Information Metric
    /// ds^2 = g_ij * d(theta^i) * d(theta^j)
    pub fn geodesic_distance(
        &self,
        detection: &DetectionEvent,
        track: &KineticTrack,
    ) -> f32 {
        let d_theta_0 = detection.range_delay - track.state_theta[0];
        let d_theta_1 = detection.doppler_shift - track.state_theta[1];

        let g = &track.fisher_info_matrix;

        // Quadratic form: dTheta^T * G * dTheta
        let dist_sq = d_theta_0 * (g[0][0] * d_theta_0 + g[0][1] * d_theta_1)
                    + d_theta_1 * (g[1][0] * d_theta_0 + g[1][1] * d_theta_1);

        dist_sq.max(0.0).sqrt()
    }

    /// Attributes a new detection to the statistically nearest track based on information geometry.
    pub fn attribute(&mut self, detection: &DetectionEvent) -> Option<u64> {
        let mut min_dist = f32::MAX;
        let mut best_track_id = None;

        for track in &self.tracks {
            let dist = self.geodesic_distance(detection, track);
            if dist < 5.0 && dist < min_dist { // Association gate threshold
                min_dist = dist;
                best_track_id = Some(track.id);
            }
        }

        best_track_id
    }
    
    pub fn seed_track(&mut self, detection: &DetectionEvent, id: u64) {
        let snr_linear = 10.0f32.powf(detection.snr_db / 10.0);
        // Estimate diagonal Fisher matrix based on inverse variance (Cramer-Rao)
        let fisher_info = [
            [snr_linear * 1e4, 0.0],
            [0.0, snr_linear * 1e2],
        ];
        
        self.tracks.push(KineticTrack {
            id,
            state_theta: [detection.range_delay, detection.doppler_shift],
            fisher_info_matrix: fisher_info,
        });
    }
}