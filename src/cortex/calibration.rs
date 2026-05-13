// SUMMARY: Dynamic CA-CFAR Calibration and Environmental Adaptation for field readiness.

pub struct EnvironmentalCalibrator {
    pub base_alpha: f32,
    pub noise_floor_estimate: f32,
}

impl EnvironmentalCalibrator {
    pub fn new(initial_alpha: f32) -> Self {
        Self {
            base_alpha: initial_alpha,
            noise_floor_estimate: -100.0, // Default deep space noise floor (dBm)
        }
    }

    /// Dynamically tunes the CFAR threshold alpha based on recent noise history
    /// Maps the Noise Floor at the user's physical location to minimize False Alarms.
    pub fn calibrate_threshold(&mut self, recent_snr_samples: &[f32]) -> f32 {
        if recent_snr_samples.is_empty() {
            return self.base_alpha;
        }

        let mean_snr: f32 = recent_snr_samples.iter().sum::<f32>() / (recent_snr_samples.len() as f32);
        
        // Adaptive sampling logic: If noise floor rises (SNR drops), increase alpha to prevent false alarms
        if mean_snr < 5.0 {
            self.base_alpha * 1.2
        } else {
            self.base_alpha * 0.9 // Increase sensitivity
        }
    }
}