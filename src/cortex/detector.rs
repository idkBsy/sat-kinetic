// SUMMARY: Cell-Averaging Constant False Alarm Rate (CA-CFAR) processor for dynamic target peak extraction.

#[derive(Debug, Clone, Copy)]
pub struct DetectionEvent {
    pub range_delay: f32,
    pub doppler_shift: f32,
    pub snr_db: f32,
}

pub struct CfarProcessor {
    pub guard_cells: usize,
    pub training_cells: usize,
    pub false_alarm_rate: f32,
}

impl CfarProcessor {
    pub fn new(guard_cells: usize, training_cells: usize, false_alarm_rate: f32) -> Self {
        Self {
            guard_cells,
            training_cells,
            false_alarm_rate,
        }
    }

    /// Evaluates the CA-CFAR algorithm over a 1D slice (placeholder for 2D Delay-Doppler map).
    /// Extracts peaks that statistically exceed the local thermal noise floor.
    pub fn extract_peaks(&self, magnitude_map: &[f32], map_width: usize) -> Vec<DetectionEvent> {
        let mut detections = Vec::new();
        let window_size = self.guard_cells + self.training_cells;
        
        if magnitude_map.len() < window_size * 2 + 1 {
            return detections;
        }

        let num_training_cells = (self.training_cells * 2) as f32;
        let scaling_factor = num_training_cells * (self.false_alarm_rate.powf(-1.0 / num_training_cells) - 1.0);

        for i in window_size..(magnitude_map.len() - window_size) {
            let mut noise_sum = 0.0;
            
            // Left training window
            for j in (i - window_size)..(i - self.guard_cells) {
                noise_sum += magnitude_map[j];
            }
            // Right training window
            for j in (i + self.guard_cells + 1)..=(i + window_size) {
                noise_sum += magnitude_map[j];
            }

            let noise_avg = noise_sum / num_training_cells;
            let threshold = scaling_factor * noise_avg;

            let cell_under_test = magnitude_map[i];
            if cell_under_test > threshold && cell_under_test > 0.0 {
                // Estimate Delay and Doppler conceptually based on linear index and Mock conversion
                let delay = (i % map_width) as f32 * 1e-6;
                let doppler = (i / map_width) as f32 * 10.0;
                
                let snr = 10.0 * (cell_under_test / (noise_avg + 1e-9)).log10();
                
                detections.push(DetectionEvent {
                    range_delay: delay,
                    doppler_shift: doppler,
                    snr_db: snr,
                });
            }
        }

        detections
    }
}