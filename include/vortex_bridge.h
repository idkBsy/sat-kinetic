// SUMMARY: FFI interface defining memory-aligned structures for Host-to-Device (H2D) transfers.

#ifndef SAT_KINETIC_VORTEX_BRIDGE_H
#define SAT_KINETIC_VORTEX_BRIDGE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

// 64-byte alignment for AVX-512 and GPU coalesced access
typedef struct __attribute__((aligned(64))) {
    float real;
    float imag;
} Complex32;

typedef struct __attribute__((aligned(64))) {
    Complex32* data;
    uint64_t length;
    uint32_t sample_rate;
} SignalBuffer;

// FFI Functions exposed from the Nucleus (HIP) layer to Cortex (Rust)
int32_t nucleus_init_stream(void** stream_handle);
int32_t nucleus_free_stream(void* stream_handle);
int32_t nucleus_execute_caf(void* stream_handle, SignalBuffer* ref, SignalBuffer* surv, float* out_delay, float* out_doppler);

// Pulse Ingestion Layer (C)
int32_t pulse_allocate_pinned_buffer(SignalBuffer* buf, uint64_t len);
void pulse_free_pinned_buffer(SignalBuffer* buf);
int32_t pulse_read_iq_file(const char* filepath, SignalBuffer* buf);

#ifdef __cplusplus
}
#endif

#endif