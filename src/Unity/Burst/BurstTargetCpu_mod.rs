use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+BurstTargetCpu")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstTargetCpu")]
    enum BurstTargetCpu: i32 {
        ARMV7A_NEON32 = 8i32,
        ARMV8A_AARCH64 = 9i32,
        ARMV8A_AARCH64_HALFFP = 11i32,
        ARMV9A = 12i32,
        AVX = 5i32,
        AVX2 = 6i32,
        Auto = 0i32,
        THUMB2_NEON32 = 10i32,
        WASM32 = 7i32,
        X64_SSE2 = 3i32,
        X64_SSE4 = 4i32,
        X86_SSE2 = 1i32,
        X86_SSE4 = 2i32,
    }
}
