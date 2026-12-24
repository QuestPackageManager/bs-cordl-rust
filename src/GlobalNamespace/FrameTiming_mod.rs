use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FrameTiming")]
cordl_type! {
    #[il2cpp("", "FrameTiming", feature = "FrameTiming")]
    class FrameTiming: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub lastRefreshFrame: i32,
            pub playerLoopRecorder: crate::Unity::Profiling::ProfilerRecorder,
            pub playerLoopPreviousCount: i32,
            pub playerLoopMilliseconds: f64,
            pub gpuRecorder: crate::Unity::Profiling::ProfilerRecorder,
            pub gpuPreviousCount: i32,
            pub gpuMilliseconds: f64,
        }
        methods {
            inst fn Awake();
            static fn GetLastFrameSampleValue(recorder: crate::Unity::Profiling::ProfilerRecorder, lastFrameCount: i32) -> i64;
            static fn Initialize();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Refresh();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            static fn get_GPUMilliseconds() -> f64;
            static fn get_PlayerLoopMilliseconds() -> f64;
        }
    }
}
