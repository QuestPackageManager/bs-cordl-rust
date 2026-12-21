use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+FrameTimingManager")]
cordl_type! {
    #[il2cpp("UnityEngine", "FrameTimingManager", feature = "UnityEngine+FrameTimingManager")]
    class FrameTimingManager: __il::Il2CppObject {
        methods {
            static fn CaptureFrameTimings();
            static fn GetLatestTimings(numFrames: u32, timings: __il::Gc<__il::Il2CppArray<crate::UnityEngine::FrameTiming>>) -> u32;
            static fn GetLatestTimings_Injected(numFrames: u32, timings: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> u32;
        }
    }
}
