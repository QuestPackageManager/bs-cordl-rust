use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+LowLevel+ProfilerMarkerDataType")]
cordl_type! {
    #[il2cpp("Unity.Profiling.LowLevel", "ProfilerMarkerDataType")]
    enum ProfilerMarkerDataType: u8 {
        Blob8 = 11u8,
        Double = 7u8,
        Float = 6u8,
        GfxResourceId = 12u8,
        InstanceId = 1u8,
        Int32 = 2u8,
        Int64 = 4u8,
        String16 = 9u8,
        UInt32 = 3u8,
        UInt64 = 5u8,
    }
}
