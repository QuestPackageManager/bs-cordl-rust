use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+LowLevel+MarkerFlags")]
cordl_type! {
    #[il2cpp("Unity.Profiling.LowLevel", "MarkerFlags")]
    enum MarkerFlags: u16 {
        AvailabilityEditor = 4u16,
        AvailabilityNonDevelopment = 8u16,
        Counter = 128u16,
        Default = 0u16,
        SampleGPU = 256u16,
        Script = 2u16,
        ScriptDeepProfiler = 64u16,
        ScriptInvoke = 32u16,
        VerbosityAdvanced = 4096u16,
        VerbosityDebug = 1024u16,
        VerbosityExternal = 3072u16,
        VerbosityInternal = 2048u16,
        Warning = 16u16,
    }
}
