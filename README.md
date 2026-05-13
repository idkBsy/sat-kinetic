# 🛰️ SAT-KINETIC
**High-Density Passive Bi-Static Radar Architecture**

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Status: Experimental](https://img.shields.io/badge/Status-Experimental-red.svg)]()
[![Platform: Linux](https://img.shields.io/badge/Platform-Linux-blue.svg)]()
[![Hardware: ROCm](https://img.shields.io/badge/Hardware-AMD%20ROCm-orange.svg)]()

> **AUTHOR:** idkBsy  
> **STATUS:** EXPERIMENTAL / SIMULATION SCAFFOLDING  

---

## ⚠️ EXPERIMENTAL DISCLAIMER & HONESTY STATEMENT
This repository is an **experimental simulation framework** engineered by **idkBsy**. 

**What is real (Production-Ready):** 
The software architecture, concurrent memory safety, kernel-level process hardening (`mlockall`), GPU DMA memory allocation (`hipHostMalloc`), and the asynchronous TUI dashboard. The system is structurally robust, thread-safe, and capable of operating 24/7 without memory leaks.

**What is simulation (Needs Implementation):** 
The mathematical cores (Digital Signal Processing and Orbital Kinematics). Currently, the system utilizes "placeholder" mathematics (e.g., identity matrices for Kalman Filters, simple complex multiplication instead of true Cross-Ambiguity Functions) to ensure the framework compiles and executes perfectly as a proof-of-concept. 

**Target Audience:** 
This project is intended for **Principal DSP Engineers and Aerospace Data Scientists**. You are expected to edit, modify, and inject your own complex mathematics (e.g., `rocFFT`, WGS84 coordinate transformations, J2 gravitational perturbations) and actual hardware APIs (`SoapySDR`) to transition this from an emulation into a live, real-world kinetic tracking instrument.

---

## 📂 KEY ARCHITECTURAL STRUCTURE

```text
sat-kinetic/
├── src/
│   ├── pulse/     # [Layer 1] Hardware Ingestion Engine (C)
│   ├── nucleus/   # [Layer 2] GPU Computational Synthesis (HIP/C++)
│   ├── cortex/    # [Layer 3] Intelligence & Attribution (Rust)
│   ├── ui/        # [Layer 4] Asynchronous Dashboard (Rust)
│   └── main.rs    # Core orchestrator & Security Sandbox
├── data/          # Emulation IQ inputs & TLE Ephemeris cache
├── include/       # FFI bridge and strict 64-byte aligned structs
├── scripts/       # Emulation, Testing, and Kernel Hardening automation
├── build.rs       # ROCm dynamic/static linkage scripts
├── Cargo.toml     # Rust manifest (Panic aborts, Fat LTO)
└── Makefile       # Polyglot orchestrator (Clang, Hipcc, Cargo)
```

---

## 🧠 ALGORITHMIC LOGIC & DATA FLOW

### Data Flow Diagram
```text
[SDR Antenna] -> (IQ Stream) -> [1. SYNAPSE] 
                                    | (Pinned Memory / Zero-Copy DMA)
                                    v
                              [2. NUCLEUS] -> (Cross-Ambiguity Function / FFT)
                                    | (Delay/Doppler Peaks)
                                    v
[TLE Cache] ----------------> [3. CORTEX] -> (CA-CFAR -> Fisher Metric -> EKF)
                                    | (ECEF Coordinates, Velocity, SNR)
                                    v
                              [4. APEX TUI] -> (Asynchronous Display & Kernel Locks)
```

### Layer Details & Mathematical Foundations

#### 1. SYNAPSE (Pulse Layer) 
*   **Logic:** Handles High-Speed Ingestion of IQ (In-phase/Quadrature) data from Software Defined Radios (SDR).
*   **Memory Structure:** Utilizes `hipHostMalloc` (Pinned Memory) to create zero-copy Direct Memory Access (DMA) pipelines straight to the GPU. Bypasses the CPU pageable memory bottleneck. Includes Adaptive Sampling control logic to prevent buffer overflows at high bandwidths (>20 MSPS).

#### 2. NUCLEUS (Synthesis Layer) 
*   **Logic:** The computational GPU engine written in C++ and HIP/ROCm.
*   **Algorithms (Scaffolded):**
    *   **Cross-Ambiguity Function (CAF):** $\chi(\tau, f) = \int s_{ref}(t) s_{surv}^*(t - \tau) e^{-j2\pi ft} dt$. Resolves Bistatic Range (Delay) and Relative Velocity (Doppler) by correlating the reference carrier with the surveillance signal.
    *   **Compressive Sensing (OMP):** Sub-Nyquist sparse reconstruction logic.
    *   **Stochastic Resonance:** Non-linear amplification designed to pull LEO satellite reflections from beneath the thermal noise floor (SNR < -20dB).

#### 3. CORTEX (Attribution Layer)
*   **Logic:** The high-level Rust intelligence engine managing the `WorldState`.
*   **Algorithms:**
    *   **CA-CFAR:** Cell-Averaging Constant False Alarm Rate. Dynamically adjusts detection thresholds ($\alpha$) based on the local environmental noise floor to reliably extract target peaks.
    *   **Riemannian Manifold:** Maps raw Delay/Doppler detections onto a statistical topology. Uses the **Fisher Information Metric** ($g_{ij}$) to calculate Geodesic Distances, attributing detections based on information density rather than naive Euclidean geometry.
    *   **Extended Kalman Filter (EKF):** A Bayesian trajectory estimator designed to convert raw bi-static parameters into absolute Earth-Centered, Earth-Fixed (ECEF) 3D coordinates.

#### 4. APEX (Command Layer)
*   **Logic:** The user interface and security sandbox.
*   **Structure:** Utilizes `ratatui` for an asynchronous, lock-free operational dashboard. Secured at the kernel level using `mlockall` to prevent cryptographic swapping of sensitive IQ data to disk.

---

## 🛠️ EXPERT RECOMMENDATIONS FOR COMPLEX REAL-WORLD USAGE

To weaponize this framework for real-world SDR arrays, a Principal DSP Engineer must execute the following structural modifications:

**1. Hardware API Injection (SoapySDR):**
*   **Target File:** `src/pulse/sdr_stream.c`
*   **Action:** Remove the `pulse_read_iq_file` emulator. Link the `SoapySDR` C-API. Use `SoapySDRDevice_setupStream()` and configure a continuous POSIX polling thread that dumps raw IQ data directly into the `SignalBuffer->data` (pinned memory array).

**2. GPU FFT Integration:**
*   **Target File:** `src/nucleus/fft_synth.hip`
*   **Action:** The current correlation kernel is a simplistic mock. You **MUST** link `rocfft` (AMD) or `cufft` (NVIDIA). Execute a Forward FFT on the reference channel, multiply by the complex conjugate of the survivor channel, and execute an Inverse FFT to construct the true Delay-Doppler matrix.

**3. Kinematic Jacobian Formulation:**
*   **Target File:** `src/cortex/tracking.rs`
*   **Action:** Replace the identity matrix `Array2::eye(2)` inside the `update()` function with the true non-linear partial derivatives (Jacobians) that map Cartesian 3D space ($x, y, z$) to Bi-static Delay ($\tau$) and Doppler shifts ($f_d$).

---

## 🚀 COMPREHENSIVE INSTALLATION GUIDE

**1. System Prerequisites:**
*   **OS:** Linux (Fedora, Arch Linux, Debian/Ubuntu)
*   **Tools:** LLVM/Clang, Rust/Cargo, CMake, Ninja, Make
*   **Hardware API:** *(Optional but recommended)* AMD ROCm SDK (`hipcc`, `rocfft`) for GPU acceleration.

**2. Clone & Provision:**
Download the repository and execute the distro-agnostic provisioner to install required system packages.
```bash
git clone https://github.com/idkBsy/sat-kinetic.git
cd sat-kinetic
chmod +x scripts/setup.sh
./scripts/setup.sh
```

**3. Build the Architecture:**
*   **For Development/Emulation Testing (Standard Build):**
    ```bash
    make build
    ```
*   **For Production Deployment (Hardened Build):**
    Enables static linking, fat LTO optimization, strips debug symbols, and applies kernel capabilities.
    ```bash
    make prod
    ```

---

## 🎯 EXECUTION INSTRUCTIONS

**1. Generate Synthetic Simulation Data:**
Before running the system in tracking mode without a physical SDR, you must generate the synthetic IQ test file. This Python script models a reference carrier and a kinetic target.
```bash
chmod +x scripts/generate_test_signal.py
./scripts/generate_test_signal.py
```
*(This will generate a 10ms, 10 MSPS data chunk located at `data/test_capture.iq`)*

**2. Engage Tracking Mode (Emulation):**
Execute the main binary and point the tracking source to the synthetic data.
```bash
./target/release/sat-kinetic track --source data/test_capture.iq
```
*(The UI will launch. Press `q` or `ESC` to trigger the forensic purge and exit the dashboard).*

**3. Run Stress Test:**
Verify the asynchronous integrity and memory-safety of your build under heavy load.
```bash
chmod +x scripts/stress_test.sh
./scripts/stress_test.sh
```

---

## 🗑️ COMPLETE UNINSTALLATION & FORENSIC PURGE

If you need to completely scrub this system and its data from your machine, follow these steps exactly:

**1. Secure Internal Purge:**
Run the internal purge command. This forces the system to zero-fill the TLE caches and RAM allocations before deletion, ensuring no residual data remains.
```bash
./target/release/sat-kinetic purge
```

**2. Remove Capabilities (If hardened):**
If you ran `make prod` or `scripts/harden.sh`, remove the `mlockall` capabilities from the binary.
```bash
sudo setcap -r target/release/sat-kinetic
```

**3. Total Directory Erasure:**
Delete the repository entirely from your filesystem.
```bash
cd ..
rm -rf sat-kinetic/
```