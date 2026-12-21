use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerMarkerDataUnit")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerMarkerDataUnit")]
    enum ProfilerMarkerDataUnit: u8 {
        Bytes = 2u8,
        Count = 3u8,
        FrequencyHz = 5u8,
        Percent = 4u8,
        TimeNanoseconds = 1u8,
        Undefined = 0u8,
    }
}
