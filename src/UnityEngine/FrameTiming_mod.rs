use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+FrameTiming")]
cordl_type! {
    #[il2cpp("UnityEngine", "FrameTiming", feature = "UnityEngine+FrameTiming")]
    struct FrameTiming {
        fields {
            pub cpuFrameTime: f64,
            pub cpuMainThreadFrameTime: f64,
            pub cpuMainThreadPresentWaitTime: f64,
            pub cpuRenderThreadFrameTime: f64,
            pub gpuFrameTime: f64,
            pub frameStartTimestamp: u64,
            pub firstSubmitTimestamp: u64,
            pub cpuTimePresentCalled: u64,
            pub cpuTimeFrameComplete: u64,
            pub heightScale: f32,
            pub widthScale: f32,
            pub syncInterval: u32,
        }
    }
}
