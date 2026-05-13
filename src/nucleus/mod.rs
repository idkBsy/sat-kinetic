// SUMMARY: Safe Rust FFI wrapper for Nucleus GPU lifecycle, VRAM allocation, and asynchronous streams.

use std::ffi::c_void;
use std::ptr;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Complex32 {
    pub real: f32,
    pub imag: f32,
}

#[repr(C)]
pub struct SignalBuffer {
    pub data: *mut Complex32,
    pub length: u64,
    pub sample_rate: u32,
}

extern "C" {
    fn nucleus_init_stream(stream_handle: *mut *mut c_void) -> i32;
    fn nucleus_free_stream(stream_handle: *mut c_void) -> i32;
    fn nucleus_execute_caf(
        stream_handle: *mut c_void,
        ref_buf: *mut SignalBuffer,
        surv_buf: *mut SignalBuffer,
        out_delay: *mut f32,
        out_doppler: *mut f32,
    ) -> i32;
}

pub struct NucleusStream {
    handle: *mut c_void,
}

impl NucleusStream {
    pub fn new() -> Result<Self, &'static str> {
        let mut handle: *mut c_void = ptr::null_mut();
        let res = unsafe { nucleus_init_stream(&mut handle) };
        if res == 0 {
            Ok(NucleusStream { handle })
        } else {
            Err("[ERR] Failed to initialize HIP stream. GPU state unrecoverable.")
        }
    }

    pub fn execute_caf(&self, ref_buf: &mut SignalBuffer, surv_buf: &mut SignalBuffer) -> Result<(f32, f32), &'static str> {
        let mut delay: f32 = 0.0;
        let mut doppler: f32 = 0.0;
        let res = unsafe {
            nucleus_execute_caf(self.handle, ref_buf as *mut _, surv_buf as *mut _, &mut delay, &mut doppler)
        };

        match res {
            0 => Ok((delay, doppler)),
            _ => Err("[ERR] HIP CAF execution failed. Panic threshold reached."),
        }
    }
}

impl Drop for NucleusStream {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            let res = unsafe { nucleus_free_stream(self.handle) };
            if res != 0 {
                // RAII enforcement; panic logic applied if de-allocation fails
                panic!("FATAL: Failed to free HIP stream. Memory leak imminent.");
            }
        }
    }
}

// Strict thread safety alignment
unsafe impl Send for NucleusStream {}
unsafe impl Sync for NucleusStream {}