use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerUtility")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerUtility", feature = "Unity+Profiling+ProfilerUtility")]
    struct ProfilerUtility, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn GetProfilerMarkerDataType<T>() -> u8;
        }
    }
}
