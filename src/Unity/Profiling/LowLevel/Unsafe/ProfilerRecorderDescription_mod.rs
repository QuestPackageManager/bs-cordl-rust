use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+LowLevel+Unsafe+ProfilerRecorderDescription")]
cordl_type! {
    #[il2cpp("Unity.Profiling.LowLevel.Unsafe", "ProfilerRecorderDescription", feature = "Unity+Profiling+LowLevel+Unsafe+ProfilerRecorderDescription")]
    struct ProfilerRecorderDescription, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<24, u64>,
        }
        accessors {
            safe fn category, set_category: crate::Unity::Profiling::ProfilerCategory = 0x0;
            safe fn flags, set_flags: crate::Unity::Profiling::LowLevel::MarkerFlags = 0x2;
            unsafe fn dataType, set_dataType: crate::Unity::Profiling::LowLevel::ProfilerMarkerDataType = 0x4;
            safe fn unitType, set_unitType: crate::Unity::Profiling::ProfilerMarkerDataUnit = 0x5;
            safe fn reserved0, set_reserved0: i32 = 0x8;
            safe fn nameUtf8Len, set_nameUtf8Len: i32 = 0xc;
            safe fn nameUtf8, set_nameUtf8: __il::Gc<__il::Il2CppObject> = 0x10;
        }
        methods {
            inst fn get_Category() -> crate::Unity::Profiling::ProfilerCategory;
            inst fn get_Flags() -> crate::Unity::Profiling::LowLevel::MarkerFlags;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
