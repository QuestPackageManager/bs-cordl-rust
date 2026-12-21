use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+LowLevel+Unsafe+ProfilerMarkerData")]
cordl_type! {
    #[il2cpp("Unity.Profiling.LowLevel.Unsafe", "ProfilerMarkerData", feature = "Unity+Profiling+LowLevel+Unsafe+ProfilerMarkerData")]
    struct ProfilerMarkerData, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
    }
}
