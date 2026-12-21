use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FrameTimeSample")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FrameTimeSample", feature = "UnityEngine+Rendering+FrameTimeSample")]
    struct FrameTimeSample {
        fields {
            pub FramesPerSecond: f32,
            pub FullFrameTime: f32,
            pub MainThreadCPUFrameTime: f32,
            pub MainThreadCPUPresentWaitTime: f32,
            pub RenderThreadCPUFrameTime: f32,
            pub GPUFrameTime: f32,
        }
        methods {
            inst fn _ctor(initValue: f32) = ".ctor";
        }
    }
}
