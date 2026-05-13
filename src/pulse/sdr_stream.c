// SUMMARY: SDR Stream Ingestion engine with Adaptive Sampling and Pinned Memory (hipHostMalloc).

#include <hip/hip_runtime.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include "../../include/vortex_bridge.h"

// Ring buffer synchronization variables for high-speed >20 MSPS bursting
static volatile uint32_t buffer_head = 0;
static volatile uint32_t buffer_tail = 0;

// Explicit Memory Tracking
int32_t pulse_allocate_pinned_buffer(SignalBuffer* buf, uint64_t len) {
    if (!buf) return -1;
    buf->length = len;
    
    // Pinned memory (hipHostMalloc) accelerates RAM to VRAM transfer by bypassing pageable memory
    hipError_t err = hipHostMalloc((void**)&buf->data, len * sizeof(Complex32), hipHostMallocDefault);
    if (err != hipSuccess) {
        fprintf(stderr, "[CRITICAL] Failed to allocate pinned memory for SDR stream.\n");
        return -1;
    }
    
    fprintf(stdout, "[INFO] Pinned memory buffer allocated: %llu samples.\n", (unsigned long long)len);
    return 0;
}

void pulse_free_pinned_buffer(SignalBuffer* buf) {
    if (buf && buf->data) {
        hipHostFree(buf->data);
        buf->data = NULL;
    }
}

// Adaptive Sampling logic to prevent buffer overflow and synchronization drifts
void pulse_adaptive_sampling_control(uint32_t current_cpu_load, uint32_t* target_rate) {
    if (current_cpu_load > 90) {
        *target_rate = (*target_rate) / 2;
        fprintf(stdout, "[WARN] CPU/GPU Duty Cycle CRITICAL. Engaging Adaptive Sampling: Dropping bandwidth to %u MSPS\n", *target_rate / 1000000);
    }
}

// Emulation Mode: Direct Binary File Reader to Pinned Memory
int32_t pulse_read_iq_file(const char* filepath, SignalBuffer* buf) {
    if (!buf || !buf->data) return -1;
    
    FILE* f = fopen(filepath, "rb");
    if (!f) {
        fprintf(stderr, "[ERR] Could not open synthetic IQ file: %s\n", filepath);
        return -1;
    }
    
    // Read directly into pinned Host Memory for zero-copy DMA queueing
    size_t expected_bytes = buf->length * sizeof(Complex32);
    size_t read_bytes = fread(buf->data, 1, expected_bytes, f);
    fclose(f);
    
    fprintf(stdout, "[INFO] Hardware Emulation: Read %zu bytes directly into Pinned Memory from %s\n", read_bytes, filepath);
    return 0;
}