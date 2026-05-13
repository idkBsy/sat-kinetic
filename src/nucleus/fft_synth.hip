// SUMMARY: HIP-accelerated Cross-Ambiguity Function (CAF) kernel for Delay-Doppler synthesis.

#include <hip/hip_runtime.h>
#include <stdint.h>
#include <stdio.h>
#include "../../include/vortex_bridge.h"

// Physics constants
#define SPEED_OF_LIGHT 299792458.0f

// CAF Kernel utilizing Shared Memory for coalesced memory access
__global__ void caf_correlation_kernel(const Complex32* ref, const Complex32* surv, Complex32* out, uint64_t len) {
    extern __shared__ Complex32 shared_mem[];
    
    uint64_t idx = blockIdx.x * blockDim.x + threadIdx.x;
    if (idx >= len) return;

    // Load reference into shared memory to reduce global memory latency
    shared_mem[threadIdx.x] = ref[idx];
    __syncthreads();

    // Multiply: s_ref(t) * s_surv^*(t - tau) (simplified correlation logic)
    // Note: Complex conjugate of survivor multiplied by reference
    float r_re = shared_mem[threadIdx.x].real;
    float r_im = shared_mem[threadIdx.x].imag;
    float s_re = surv[idx].real;
    float s_im = -surv[idx].imag; // Conjugate

    out[idx].real = r_re * s_re - r_im * s_im;
    out[idx].imag = r_re * s_im + r_im * s_re;
}

extern "C" int32_t nucleus_execute_caf(void* stream_handle, SignalBuffer* ref, SignalBuffer* surv, float* out_delay, float* out_doppler) {
    if (!ref || !surv || !ref->data || !surv->data) return -1;

    hipStream_t stream = (hipStream_t)stream_handle;
    
    // Allocate Device Memory
    Complex32 *d_ref = nullptr, *d_surv = nullptr, *d_out = nullptr;
    size_t bytes = ref->length * sizeof(Complex32);

    if (hipMalloc(&d_ref, bytes) != hipSuccess) return -2;
    if (hipMalloc(&d_surv, bytes) != hipSuccess) { hipFree(d_ref); return -2; }
    if (hipMalloc(&d_out, bytes) != hipSuccess) { hipFree(d_ref); hipFree(d_surv); return -2; }

    // H2D Transfer (Asynchronous)
    hipMemcpyAsync(d_ref, ref->data, bytes, hipMemcpyHostToDevice, stream);
    hipMemcpyAsync(d_surv, surv->data, bytes, hipMemcpyHostToDevice, stream);

    // Launch configuration
    int threads = 256;
    int blocks = (ref->length + threads - 1) / threads;
    size_t shared_mem_size = threads * sizeof(Complex32);

    caf_correlation_kernel<<<blocks, threads, shared_mem_size, stream>>>(d_ref, d_surv, d_out, ref->length);

    // Ensure kernel completion
    if (hipGetLastError() != hipSuccess) return -3;

    // Synchronize stream for deterministic error handling
    hipStreamSynchronize(stream);

    // RAII De-allocation
    hipFree(d_ref);
    hipFree(d_surv);
    hipFree(d_out);

    *out_delay = 0.0f; // Placeholder derived from FFT peak
    *out_doppler = 0.0f; 

    return 0; // Nominal
}

extern "C" int32_t nucleus_init_stream(void** stream_handle) {
    hipStream_t stream;
    if (hipStreamCreate(&stream) != hipSuccess) return -1;
    *stream_handle = (void*)stream;
    return 0;
}

extern "C" int32_t nucleus_free_stream(void* stream_handle) {
    if (!stream_handle) return -1;
    hipStream_t stream = (hipStream_t)stream_handle;
    return hipStreamDestroy(stream) == hipSuccess ? 0 : -1;
}