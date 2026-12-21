use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerRecorderOptions")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerRecorderOptions")]
    enum ProfilerRecorderOptions: i32 {
        CollectOnlyOnCurrentThread = 4i32,
        Default = 24i32,
        GpuRecorder = 64i32,
        KeepAliveDuringDomainReload = 2i32,
        None = 0i32,
        StartImmediately = 1i32,
        SumAllSamplesInFrame = 16i32,
        WrapAroundWhenCapacityReached = 8i32,
    }
}
