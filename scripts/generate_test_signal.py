#!/usr/bin/env python3
# SUMMARY: Synthetic IQ signal generator simulating a reference carrier and Doppler-shifted kinetic reflection.

import os

try:
    import numpy as np
except ImportError:
    import subprocess
    import sys

    print("[SYS] Installing NumPy for signal generation...")
    subprocess.check_call([sys.executable, "-m", "pip", "install", "numpy"])
    import numpy as np


def generate_signal():
    fs = 10e6  # 10 MSPS
    duration = 0.01  # 10ms
    t = np.arange(0, duration, 1 / fs)

    # Reference Carrier
    f_ref = 1e6  # 1 MHz
    ref_signal = np.exp(1j * 2 * np.pi * f_ref * t)

    # Target Reflection (Delayed and Doppler Shifted)
    delay = 10e-6  # 10 us
    doppler = 500  # 500 Hz
    delay_samples = int(delay * fs)

    surv_signal = np.zeros_like(ref_signal)
    surv_signal[delay_samples:] = 0.1 * np.exp(
        1j * 2 * np.pi * (f_ref + doppler) * t[:-delay_samples]
    )

    noise_power = 0.01
    ref_signal += np.sqrt(noise_power / 2) * (
        np.random.randn(len(t)) + 1j * np.random.randn(len(t))
    )
    surv_signal += np.sqrt(noise_power / 2) * (
        np.random.randn(len(t)) + 1j * np.random.randn(len(t))
    )

    combined = ref_signal + surv_signal
    iq_interleaved = np.empty((combined.size * 2,), dtype=np.float32)
    iq_interleaved[0::2] = combined.real
    iq_interleaved[1::2] = combined.imag

    os.makedirs("data", exist_ok=True)
    out_path = "data/test_capture.iq"
    iq_interleaved.tofile(out_path)
    print(f"[SYS] Synthetic IQ data written to {out_path} (10ms, 10MSPS)")


if __name__ == "__main__":
    generate_signal()
