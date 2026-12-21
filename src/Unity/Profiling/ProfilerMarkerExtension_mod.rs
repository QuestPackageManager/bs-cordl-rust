use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerMarkerExtension")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerMarkerExtension", feature = "Unity+Profiling+ProfilerMarkerExtension")]
    class ProfilerMarkerExtension: __il::Il2CppObject {
        methods {
            static fn Begin_Il2CppString6(marker: crate::Unity::Profiling::ProfilerMarker, metadata: __il::Gc<__il::Il2CppString>) = "Begin";
            static fn Begin_f32_4(marker: crate::Unity::Profiling::ProfilerMarker, metadata: f32) = "Begin";
            static fn Begin_f64_5(marker: crate::Unity::Profiling::ProfilerMarker, metadata: f64) = "Begin";
            static fn Begin_i32_0(marker: crate::Unity::Profiling::ProfilerMarker, metadata: i32) = "Begin";
            static fn Begin_i64_2(marker: crate::Unity::Profiling::ProfilerMarker, metadata: i64) = "Begin";
            static fn Begin_u32_1(marker: crate::Unity::Profiling::ProfilerMarker, metadata: u32) = "Begin";
            static fn Begin_u64_3(marker: crate::Unity::Profiling::ProfilerMarker, metadata: u64) = "Begin";
        }
    }
}
